//! Platform services: local time, the export folder, and on Android the share menu.

use icudrip_core::ivtime::DateTime;

/// The current local date and time of the phone.
pub fn local_now() -> DateTime {
    // SAFETY: time and localtime_r only write into the values that we pass.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        DateTime {
            year: tm.tm_year as i64 + 1900,
            month: tm.tm_mon as u32 + 1,
            day: tm.tm_mday as u32,
            hour: tm.tm_hour as u32,
            minute: tm.tm_min as u32,
        }
    }
}

#[cfg(target_os = "android")]
pub use android::{export_dir, init, share_file};

#[cfg(not(target_os = "android"))]
pub fn export_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("icudrip-exports")
}

#[cfg(not(target_os = "android"))]
pub fn share_file(path: &std::path::Path, _mime: &str, _title: &str) -> Result<(), String> {
    eprintln!("export written: {}", path.display());
    Ok(())
}

#[cfg(target_os = "android")]
mod android {
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    use jni::objects::{JObject, JValue};
    use jni::JNIEnv;

    static APP: OnceLock<slint::android::AndroidApp> = OnceLock::new();

    /// The FileProvider authority. It must agree with AndroidManifest.xml.
    const AUTHORITY: &str = "com.almanalaysay.icudripcalculator.exports";

    pub fn init(app: slint::android::AndroidApp) {
        let _ = APP.set(app);
    }

    /// files/exports inside the app's private storage. res/xml/file_paths.xml shares it.
    pub fn export_dir() -> PathBuf {
        let base = APP
            .get()
            .and_then(|a| a.internal_data_path())
            .unwrap_or_else(std::env::temp_dir);
        base.join("exports")
    }

    /// Opens the Android share menu for a file in the export folder.
    pub fn share_file(path: &Path, mime: &str, title: &str) -> Result<(), String> {
        let app = APP.get().ok_or("the app is not ready")?;
        // SAFETY: android-activity gives valid pointers to the VM and to the activity for the
        // life of the app.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }
            .map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        // The UI thread stays attached to the VM, so local references live until the app ends.
        // A local frame frees the references that share() creates (about 20) when it returns.
        let result = env.with_local_frame(64, |env| share(env, &activity, path, mime, title));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        result.map_err(|e| e.to_string())
    }

    fn share(
        env: &mut JNIEnv,
        activity: &JObject,
        path: &Path,
        mime: &str,
        title: &str,
    ) -> jni::errors::Result<()> {
        // A native thread finds only system classes with FindClass: load the AndroidX class
        // through the activity's class loader.
        let loader = env
            .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
            .l()?;
        let class_name = env.new_string("androidx.core.content.FileProvider")?;
        let provider = env
            .call_method(
                &loader,
                "loadClass",
                "(Ljava/lang/String;)Ljava/lang/Class;",
                &[JValue::Object(&class_name)],
            )?
            .l()?;
        let jpath = env.new_string(path.to_string_lossy())?;
        let file = env.new_object(
            "java/io/File",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&jpath)],
        )?;
        let authority = env.new_string(AUTHORITY)?;
        let uri = env
            .call_static_method(
                jni::objects::JClass::from(provider),
                "getUriForFile",
                "(Landroid/content/Context;Ljava/lang/String;Ljava/io/File;)Landroid/net/Uri;",
                &[
                    JValue::Object(activity),
                    JValue::Object(&authority),
                    JValue::Object(&file),
                ],
            )?
            .l()?;

        let action = env
            .get_static_field(
                "android/content/Intent",
                "ACTION_SEND",
                "Ljava/lang/String;",
            )?
            .l()?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&action)],
        )?;
        let jmime = env.new_string(mime)?;
        env.call_method(
            &intent,
            "setType",
            "(Ljava/lang/String;)Landroid/content/Intent;",
            &[JValue::Object(&jmime)],
        )?;
        let extra = env
            .get_static_field(
                "android/content/Intent",
                "EXTRA_STREAM",
                "Ljava/lang/String;",
            )?
            .l()?;
        env.call_method(
            &intent,
            "putExtra",
            "(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;",
            &[JValue::Object(&extra), JValue::Object(&uri)],
        )?;
        let label = env.new_string(title)?;
        let clip = env
            .call_static_method(
                "android/content/ClipData",
                "newRawUri",
                "(Ljava/lang/CharSequence;Landroid/net/Uri;)Landroid/content/ClipData;",
                &[JValue::Object(&label), JValue::Object(&uri)],
            )?
            .l()?;
        env.call_method(
            &intent,
            "setClipData",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&clip)],
        )?;
        // Intent.FLAG_GRANT_READ_URI_PERMISSION
        env.call_method(
            &intent,
            "addFlags",
            "(I)Landroid/content/Intent;",
            &[JValue::Int(1)],
        )?;
        let chooser = env
            .call_static_method(
                "android/content/Intent",
                "createChooser",
                "(Landroid/content/Intent;Ljava/lang/CharSequence;)Landroid/content/Intent;",
                &[JValue::Object(&intent), JValue::Object(&label)],
            )?
            .l()?;
        env.call_method(
            activity,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&chooser)],
        )?;
        Ok(())
    }
}
