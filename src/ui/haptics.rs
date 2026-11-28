//! Short vibrations on Android (no-op elsewhere). Respects the Vibration setting.

/// Buzz for `ms` milliseconds if vibration is enabled.
pub fn buzz(ms: i64) {
    if super::settings::get().vibration {
        vibrate(ms);
    }
}

#[cfg(target_os = "android")]
fn vibrate(ms: i64) {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    // Activity.getSystemService("vibrator").vibrate(ms), with every step checked so a
    // missing service or permission can never crash the game.
    unsafe {
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            return;
        }
        let e = &**env;
        let (Some(get_class), Some(get_mid), Some(call_obj), Some(call_void), Some(new_str), Some(exc_check), Some(exc_clear), Some(del)) = (
            e.GetObjectClass,
            e.GetMethodID,
            e.CallObjectMethod,
            e.CallVoidMethod,
            e.NewStringUTF,
            e.ExceptionCheck,
            e.ExceptionClear,
            e.DeleteLocalRef,
        ) else {
            return;
        };
        let failed = |env: *mut ndk_sys::JNIEnv| {
            if exc_check(env) != 0 {
                exc_clear(env);
                true
            } else {
                false
            }
        };
        let cls = get_class(env, ACTIVITY);
        let mid = get_mid(env, cls, c"getSystemService".as_ptr(), c"(Ljava/lang/String;)Ljava/lang/Object;".as_ptr());
        if failed(env) || mid.is_null() {
            del(env, cls);
            return;
        }
        let name = new_str(env, c"vibrator".as_ptr());
        let vib = call_obj(env, ACTIVITY, mid, name);
        if failed(env) || vib.is_null() {
            del(env, name);
            del(env, cls);
            return;
        }
        let vcls = get_class(env, vib);
        let vmid = get_mid(env, vcls, c"vibrate".as_ptr(), c"(J)V".as_ptr());
        if !failed(env) && !vmid.is_null() {
            call_void(env, vib, vmid, ms as ndk_sys::jlong);
            failed(env);
        }
        del(env, vcls);
        del(env, vib);
        del(env, name);
        del(env, cls);
    }
}

#[cfg(not(target_os = "android"))]
fn vibrate(_ms: i64) {}
