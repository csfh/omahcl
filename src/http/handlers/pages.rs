use laravel::prelude::*;

pub async fn home() -> &'static str {
    "Omarchy HCL"
}

/// Temporary: echoes the address the app resolves for the caller, and the proxy headers it saw,
/// to check client IPs behind Cloudflare and Cloud before rate limits rely on them. It stores
/// and logs nothing. Delete before cutover.
pub async fn spike_ip(request: Request) -> String {
    format!(
        "ip: {}\nx-forwarded-for: {}\ncf-connecting-ip: {}\n",
        request.ip(),
        request.header("x-forwarded-for").unwrap_or("-"),
        request.header("cf-connecting-ip").unwrap_or("-"),
    )
}

pub async fn sign_in() -> &'static str {
    "Sign in"
}

pub async fn admin() -> &'static str {
    "Admin"
}
