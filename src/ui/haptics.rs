//! Short vibrations on Android (no-op elsewhere). Respects the Vibration setting.

/// Buzz for `ms` milliseconds if vibration is enabled.
pub fn buzz(ms: i64) {
    if super::settings::get().vibration {
        #[cfg(target_os = "android")]
        log(c"buzz");
        vibrate(ms);
    } else {
        #[cfg(target_os = "android")]
        log(c"buzz skipped: vibration setting is off");
    }
}

#[cfg(target_os = "android")]
fn log(msg: &std::ffi::CStr) {
    use macroquad::miniquad::native::android::ndk_sys;
    unsafe {
        ndk_sys::__android_log_write(ndk_sys::android_LogPriority_ANDROID_LOG_INFO as _, c"EmberfallHaptics".as_ptr(), msg.as_ptr());
    }
}

#[cfg(target_os = "android")]
fn vibrate(ms: i64) {
    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    // Activity.getSystemService("vibrator"), then
    //   Android 8+: vibrator.vibrate(VibrationEffect.createOneShot(ms, DEFAULT_AMPLITUDE))
    //   older:      vibrator.vibrate(ms)
    // Every step is checked (and logged under "EmberfallHaptics") so a missing service or
    // permission can never crash the game.
    unsafe {
        let env = attach_jni_env();
        if env.is_null() || ACTIVITY.is_null() {
            log(c"no JNI env or activity");
            return;
        }
        let e = &**env;
        let (
            Some(get_class),
            Some(find_class),
            Some(get_mid),
            Some(get_static_mid),
            Some(call_obj),
            Some(call_static_obj),
            Some(call_void),
            Some(new_str),
            Some(exc_check),
            Some(exc_clear),
            Some(del),
        ) = (
            e.GetObjectClass,
            e.FindClass,
            e.GetMethodID,
            e.GetStaticMethodID,
            e.CallObjectMethod,
            e.CallStaticObjectMethod,
            e.CallVoidMethod,
            e.NewStringUTF,
            e.ExceptionCheck,
            e.ExceptionClear,
            e.DeleteLocalRef,
        )
        else {
            log(c"JNI functions missing");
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
            log(c"getSystemService not found");
            del(env, cls);
            return;
        }
        let name = new_str(env, c"vibrator".as_ptr());
        let vib = call_obj(env, ACTIVITY, mid, name);
        if failed(env) || vib.is_null() {
            log(c"no vibrator service");
            del(env, name);
            del(env, cls);
            return;
        }
        let vcls = get_class(env, vib);
        let mut done = false;
        // Android 8+ (API 26): VibrationEffect.createOneShot(ms, -1 = DEFAULT_AMPLITUDE).
        let ecls = find_class(env, c"android/os/VibrationEffect".as_ptr());
        if failed(env) || ecls.is_null() {
            log(c"VibrationEffect missing (old Android): using vibrate(long)");
        } else {
            let one_shot = get_static_mid(env, ecls, c"createOneShot".as_ptr(), c"(JI)Landroid/os/VibrationEffect;".as_ptr());
            let vmid = get_mid(env, vcls, c"vibrate".as_ptr(), c"(Landroid/os/VibrationEffect;)V".as_ptr());
            if !failed(env) && !one_shot.is_null() && !vmid.is_null() {
                let effect = call_static_obj(env, ecls, one_shot, ms as ndk_sys::jlong, -1 as ndk_sys::jint);
                if !failed(env) && !effect.is_null() {
                    call_void(env, vib, vmid, effect);
                    done = !failed(env);
                    if !done {
                        log(c"vibrate(VibrationEffect) threw (permission?)");
                    }
                    del(env, effect);
                } else {
                    log(c"createOneShot failed");
                }
            } else {
                log(c"VibrationEffect methods not found");
            }
            del(env, ecls);
        }
        if !done {
            let vmid = get_mid(env, vcls, c"vibrate".as_ptr(), c"(J)V".as_ptr());
            if !failed(env) && !vmid.is_null() {
                call_void(env, vib, vmid, ms as ndk_sys::jlong);
                if failed(env) {
                    log(c"vibrate(long) threw (permission?)");
                }
            } else {
                log(c"vibrate(long) not found");
            }
        }
        del(env, vcls);
        del(env, vib);
        del(env, name);
        del(env, cls);
    }
}

#[cfg(not(target_os = "android"))]
fn vibrate(_ms: i64) {}
