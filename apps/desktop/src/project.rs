//! The app's name and id. The same values are in apps/ios/project.yml (CFBundleDisplayName,
//! PRODUCT_BUNDLE_IDENTIFIER) and apps/android (strings.xml `app_name`, `applicationId`).

/// Display name: window title and wordmark.
pub const NAME: &str = "xong";
/// Store id; also the folder under the OS data dir.
pub const APP_ID: &str = "dev.starter.app";
