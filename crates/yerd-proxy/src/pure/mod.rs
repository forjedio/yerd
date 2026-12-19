//! Pure (synchronous, runtime-free, I/O-free) helpers.

pub mod base64;
pub mod cgi_head;
pub mod cgi_params;
pub mod fcgi_codec;
pub mod insights_ignore;
pub mod query;
pub mod redirect;
pub mod response_headers;
pub mod route_rules;
pub mod try_files;
pub mod tunnel;
pub mod unbound;
pub mod warmup;
