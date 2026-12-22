//! Rewarded ads and in-app purchases, behind one small interface.
//!
//! The game only ever calls:
//! - `ads_on()` / `store_on()`: should ad buttons / Buy buttons show at all?
//! - `request_ad(placement)` and later `take_reward(placement)`: watch an ad, then
//!   (if it was watched to the end) collect the reward. Rewards arrive later, because
//!   a real ad plays on its own screen and reports back when it closes.
//! - `buy(product)` and later `take_purchases()`: the same for purchases.
//!
//! Today the backend is a **mock** in every build (owner, 20 Dec: demo ads in the Real
//! build too until the Play Console account exists): a stand-in advert screen with a
//! countdown, and a stand-in purchase sheet that charges nothing. Replace it with
//! `Backend::Play` for the Google Play release (`Backend::Off` hides ads and Buy buttons).
//!
//! **To connect the real systems (Google Play release):** add a `Backend::Play` that
//! calls Java through JNI: AdMob's `RewardedAd.show()` for `request_ad`, and Play
//! Billing's `launchBillingFlow` for `buy`. The Java side reports back ("rewarded",
//! "closed", "purchased <id>", "owned <ids>" on start-up to restore purchases) and
//! `poll()` turns those into the same events the mock produces. Nothing else in the
//! game changes. Product ids below are the ones to create in Play Console.

use std::cell::RefCell;

/// Where a rewarded ad is offered. Each has its own reward and limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// Chapter clear: the chapter's gold again (once per chapter).
    DoubleGold,
    /// Camp: a gift of gold (once per camp).
    CampGift,
    /// Arena defeat: the bet back (once per camp).
    ArenaRefund,
    /// Shop: 20% off the next purchase (once per camp).
    ShopDiscount,
    /// Choose your units: a legendary hero for this chapter (once per chapter).
    LegendTrial,
}

impl Placement {
    /// The key kept in the campaign so the "once per camp / chapter" limits survive saving.
    pub fn key(self) -> &'static str {
        match self {
            Placement::DoubleGold => "double_gold",
            Placement::CampGift => "camp_gift",
            Placement::ArenaRefund => "arena_refund",
            Placement::ShopDiscount => "shop_discount",
            Placement::LegendTrial => "legend_trial",
        }
    }
    /// (Used by the Google Play backend, still to come.)
    #[allow(dead_code)]
    /// AdMob ad unit for each placement (one rewarded unit each, so earnings show per spot).
    pub fn ad_unit(self) -> &'static str {
        // Google's public test unit until the real ones exist.
        "ca-app-pub-3940256099942544/5224354917"
    }
}

/// Something that can be bought. Ids match the products to create in Play Console.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Product {
    RemoveAds,
    Legend(String),
}

// `id` / `from_id` are what the Google Play backend sends and receives.
#[allow(dead_code)]
impl Product {
    pub fn id(&self) -> String {
        match self {
            Product::RemoveAds => "remove_ads".to_string(),
            Product::Legend(n) => format!("legend_{}", n.to_lowercase()),
        }
    }
    pub fn from_id(id: &str) -> Option<Product> {
        if id == "remove_ads" {
            return Some(Product::RemoveAds);
        }
        let n = id.strip_prefix("legend_")?;
        crate::logic::campaign::LEGENDS.iter().find(|l| l.to_lowercase() == n).map(|l| Product::Legend(l.to_string()))
    }
    /// Shown before Play reports the real, local price.
    pub fn price_hint(&self) -> &'static str {
        "$2.99"
    }
    pub fn title(&self) -> String {
        match self {
            Product::RemoveAds => "Remove Ads".to_string(),
            Product::Legend(n) => crate::logic::campaign::legend_title(n).to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// No ads or store (Real build until Google Play is connected; web).
    Off,
    /// Test builds: stand-in screens, nothing is charged.
    Mock,
}

#[derive(Clone, Debug, PartialEq)]
enum Showing {
    /// A mock advert for `placement`, `elapsed` seconds in.
    Ad { placement: Placement, elapsed: f32 },
    /// A mock purchase sheet.
    Buy(Product),
}

/// Seconds the mock advert runs before it can be closed with a reward.
pub const MOCK_AD_SECONDS: f32 = 5.0;

struct State {
    backend: Backend,
    remove_ads: bool,
    showing: Option<Showing>,
    rewards: Vec<Placement>,
    purchases: Vec<Product>,
    notice: Option<String>,
    /// An advert or sheet opened this frame: the tap that opened it must not also press
    /// one of its buttons.
    fresh: bool,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        backend: Backend::Mock,
        remove_ads: false,
        showing: None,
        rewards: Vec::new(),
        purchases: Vec::new(),
        notice: None,
        fresh: false,
    }) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Tests, and desktop trailer recording (`EMBERFALL_TRAILER=1` turns ads off).
#[cfg(any(test, not(any(target_arch = "wasm32", target_os = "android"))))]
pub fn set_backend(b: Backend) {
    with(|s| {
        s.backend = b;
        s.showing = None;
        s.rewards.clear();
        s.purchases.clear();
        s.notice = None;
    });
}

/// Whether ad buttons show (a backend exists). With Remove Ads they still show, and
/// pay out at once without an advert.
pub fn ads_on() -> bool {
    with(|s| s.backend != Backend::Off)
}

/// Whether Buy buttons work.
pub fn store_on() -> bool {
    with(|s| s.backend != Backend::Off)
}

/// Remove Ads owned: rewards come without watching. Kept in the profile (and, with
/// Google Play, restored from the account).
pub fn set_remove_ads(on: bool) {
    with(|s| s.remove_ads = on);
}

pub fn remove_ads() -> bool {
    with(|s| s.remove_ads)
}

/// An ad or purchase sheet is on screen (it takes all input).
pub fn busy() -> bool {
    with(|s| s.showing.is_some())
}

/// Starts a rewarded ad for `p`. The reward arrives through `take_reward`.
pub fn request_ad(p: Placement) {
    with(|s| {
        if s.backend == Backend::Off || s.showing.is_some() {
            return;
        }
        if s.remove_ads {
            s.rewards.push(p);
            return;
        }
        s.showing = Some(Showing::Ad { placement: p, elapsed: 0.0 });
        s.fresh = true;
    });
}

/// True once, after an ad for `p` was watched to the end.
pub fn take_reward(p: Placement) -> bool {
    with(|s| match s.rewards.iter().position(|r| *r == p) {
        Some(i) => {
            s.rewards.remove(i);
            true
        }
        None => false,
    })
}

/// True on the frame an advert or sheet opened (then clears).
pub fn take_fresh() -> bool {
    with(|s| std::mem::replace(&mut s.fresh, false))
}

/// Starts buying `p`. Completed purchases arrive through `take_purchases`.
pub fn buy(p: Product) {
    with(|s| {
        if s.backend != Backend::Off && s.showing.is_none() {
            s.showing = Some(Showing::Buy(p));
            s.fresh = true;
        }
    });
}

pub fn take_purchases() -> Vec<Product> {
    with(|s| std::mem::take(&mut s.purchases))
}

/// A short message for the player ("Ad closed early: no reward").
pub fn take_notice() -> Option<String> {
    with(|s| s.notice.take())
}

/// Moves the mock advert's clock on.
pub fn tick(dt: f32) {
    with(|s| {
        if let Some(Showing::Ad { elapsed, .. }) = &mut s.showing {
            *elapsed += dt;
        }
    });
}

/// Closes the advert: watched to the end pays the reward, closed early pays nothing.
pub fn close_ad() {
    with(|s| {
        if let Some(Showing::Ad { placement, elapsed }) = s.showing.clone() {
            s.showing = None;
            if elapsed >= MOCK_AD_SECONDS {
                s.rewards.push(placement);
            } else {
                s.notice = Some("Ad closed early: no reward.".to_string());
            }
        }
    });
}

/// Answers the purchase sheet.
pub fn answer_buy(confirm: bool) {
    with(|s| {
        if let Some(Showing::Buy(p)) = s.showing.clone() {
            s.showing = None;
            if confirm {
                if p == Product::RemoveAds {
                    s.remove_ads = true;
                }
                s.purchases.push(p);
            } else {
                s.notice = Some("Purchase cancelled.".to_string());
            }
        }
    });
}

/// Draws the mock advert or purchase sheet over everything, using `input`.
pub fn draw(input: &mut super::widgets::Input, dt: f32) {
    use super::widgets::*;
    use macroquad::prelude::*;
    tick(dt);
    let Some(showing) = with(|s| s.showing.clone()) else { return };
    let (w, h) = (screen_width(), screen_height());
    let u = ui_unit();
    match showing {
        Showing::Ad { placement, elapsed } => {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.03, 0.03, 0.06, 1.0));
            let t = (elapsed / MOCK_AD_SECONDS).min(1.0);
            // A slowly turning pattern, so it reads as "something playing".
            for i in 0..12 {
                let a = elapsed * 0.6 + i as f32 * std::f32::consts::TAU / 12.0;
                let r = h * 0.32;
                draw_circle(w / 2.0 + a.cos() * r, h * 0.45 + a.sin() * r * 0.6, u * 0.5, Color::new(0.95, 0.7, 0.25, 0.25 + 0.05 * (i % 3) as f32));
            }
            text_centered("ADVERT (DEMO)", w / 2.0, h * 0.38, u * 2.0, ACCENT);
            text_centered("A real ad plays here in the Google Play version.", w / 2.0, h * 0.38 + u * 1.6, u * 0.8, INK);
            text_centered(&format!("Reward: {}", reward_text(placement)), w / 2.0, h * 0.38 + u * 2.8, u * 0.8, GOOD);
            let bar = Rect::new(w * 0.25, h * 0.62, w * 0.5, u * 0.5);
            draw_rectangle(bar.x, bar.y, bar.w, bar.h, Color::new(1.0, 1.0, 1.0, 0.15));
            draw_rectangle(bar.x, bar.y, bar.w * t, bar.h, ACCENT);
            let bw = (u * 9.0).floor();
            let bh = (u * 2.1).floor();
            let done = elapsed >= MOCK_AD_SECONDS;
            if done {
                if button(input, Rect::new((w - bw) / 2.0, h * 0.7, bw, bh), "Close & collect", ButtonStyle::Primary, u * 0.9) {
                    close_ad();
                }
            } else {
                let left = (MOCK_AD_SECONDS - elapsed).ceil() as i32;
                text_centered(&format!("Reward in {}...", left), w / 2.0, h * 0.7 + bh * 0.6, u * 0.9, DIM);
            }
            // Closing early is allowed (and pays nothing), as real ads do.
            let x = Rect::new(w - u * 3.0, u * 0.6, u * 2.4, u * 2.4);
            if !done && button(input, x, "X", ButtonStyle::Normal, u) {
                close_ad();
            }
        }
        Showing::Buy(p) => {
            draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.7));
            let pw = (u * 24.0).min(w - u * 2.0);
            let ph = u * 10.0;
            let r = Rect::new((w - pw) / 2.0, (h - ph) / 2.0, pw, ph);
            window(r, 1.0);
            text("Demo purchase", r.x + u * 1.2, r.y + u * 1.9, u, ACCENT);
            let title = p.title();
            let mut ts = u * 0.9;
            while ts > 8.0 && text_w(&title, ts) > pw - u * 2.4 {
                ts -= 1.0;
            }
            text(&title, r.x + u * 1.2, r.y + u * 3.4, ts, INK);
            text(&format!("Price on Google Play: {} (set in Play Console)", p.price_hint()), r.x + u * 1.2, r.y + u * 4.6, u * 0.65, DIM);
            text("Demo: nothing is charged.", r.x + u * 1.2, r.y + u * 5.6, u * 0.65, GOOD);
            let bw = ((pw - u * 3.0) / 2.0).floor();
            let bh = (u * 2.1).floor();
            let by = r.y + ph - bh - u * 1.0;
            if button(input, Rect::new(r.x + u, by, bw, bh), "Cancel", ButtonStyle::Normal, u * 0.9) {
                answer_buy(false);
            }
            if button(input, Rect::new(r.x + u * 2.0 + bw, by, bw, bh), "Buy (free)", ButtonStyle::Primary, u * 0.9) {
                answer_buy(true);
            }
        }
    }
    // Nothing behind the ad takes the tap.
    input.take();
}

/// What each placement pays, as shown on the advert.
pub fn reward_text(p: Placement) -> &'static str {
    match p {
        Placement::DoubleGold => "the chapter's gold again",
        Placement::CampGift => "a gift of gold",
        Placement::ArenaRefund => "your bet back",
        Placement::ShopDiscount => "20% off your next purchase",
        Placement::LegendTrial => "a legendary hero for this chapter",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reward_only_after_the_whole_ad() {
        set_backend(Backend::Mock);
        set_remove_ads(false);
        request_ad(Placement::CampGift);
        assert!(busy());
        tick(MOCK_AD_SECONDS - 1.0);
        close_ad();
        assert!(!busy());
        assert!(!take_reward(Placement::CampGift), "closed early: nothing");
        assert!(take_notice().is_some());
        request_ad(Placement::CampGift);
        tick(MOCK_AD_SECONDS);
        close_ad();
        assert!(!take_reward(Placement::DoubleGold), "only the placement that was watched");
        assert!(take_reward(Placement::CampGift));
        assert!(!take_reward(Placement::CampGift), "paid once");
    }

    #[test]
    fn remove_ads_pays_without_an_advert() {
        set_backend(Backend::Mock);
        set_remove_ads(true);
        request_ad(Placement::DoubleGold);
        assert!(!busy());
        assert!(take_reward(Placement::DoubleGold));
        set_remove_ads(false);
    }

    #[test]
    fn no_backend_no_ads_or_purchases() {
        set_backend(Backend::Off);
        assert!(!ads_on() && !store_on());
        request_ad(Placement::CampGift);
        buy(Product::RemoveAds);
        assert!(!busy());
        assert!(!take_reward(Placement::CampGift));
        assert!(take_purchases().is_empty());
        set_backend(Backend::Mock);
    }

    #[test]
    fn purchases_need_a_yes() {
        set_backend(Backend::Mock);
        set_remove_ads(false);
        buy(Product::Legend("Hilde".into()));
        answer_buy(false);
        assert!(take_purchases().is_empty());
        buy(Product::RemoveAds);
        answer_buy(true);
        assert_eq!(take_purchases(), vec![Product::RemoveAds]);
        assert!(remove_ads());
        set_remove_ads(false);
    }

    #[test]
    fn product_ids_round_trip() {
        for p in [Product::RemoveAds, Product::Legend("Hilde".into()), Product::Legend("Ren".into())] {
            assert_eq!(Product::from_id(&p.id()), Some(p));
        }
        assert_eq!(Product::from_id("legend_nobody"), None);
    }
}
