//! https の通信を、一件ごとに別のスレッドで行う。
//!
//! 主な機能
//! - Cookie と認証情報を付けず、通常の通信は転送をたどらない
//! - 画像の取得は、https の転送をたどる
//! - 上限を超えた応答の打ち切り
//!
//! 証明書の検証は OS に任せる。内容は記録しない。

use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig};
use velix_platform::{
	DeviceError, HTTP_IMAGE_BYTES, HTTP_RESPONSE_BYTES, HttpRequest, HttpResponse, ServiceReply,
};

use crate::native::{Outcome, deliver};

/// OS 側の時間切れ（秒）。SDK が指定できる最長の 120 秒より長くし、先に SDK が中止する。
const LIMIT: u64 = 130;

/// 通信を始める。中止した依頼の結果は Engine が捨てる。
pub(crate) fn start(token: u64, request: HttpRequest) -> Result<(), DeviceError> {
	std::thread::Builder::new()
		.name("velix-network".to_owned())
		.spawn(move || deliver(Outcome::Reply(token, run(request))))
		.map(|_| ())
		.map_err(|_| DeviceError::Io)
}

/// OS の失敗を、固定の種類に直す。
fn failure(error: ureq::Error) -> DeviceError {
	match error {
		ureq::Error::Timeout(_) => DeviceError::Timeout,
		ureq::Error::BodyExceedsLimit(_) => DeviceError::TooLarge,
		_ => DeviceError::Io,
	}
}

/// 一件を最後まで読む。
fn run(request: HttpRequest) -> Result<ServiceReply, DeviceError> {
	let tls = TlsConfig::builder()
		.root_certs(RootCerts::PlatformVerifier)
		.build();
	let agent: ureq::Agent = ureq::Agent::config_builder()
		.http_status_as_error(false)
		.https_only(true)
		.max_redirects(if request.binary { 5 } else { 0 })
		.max_redirects_will_error(false)
		.timeout_global(Some(Duration::from_secs(LIMIT)))
		.tls_config(tls)
		.build()
		.into();
	let mut builder = ureq::http::Request::builder()
		.method(request.method.as_str())
		.uri(request.url.as_str());

	for (name, value) in &request.headers {
		builder = builder.header(name, value);
	}

	let mut response = match request.body {
		Some(body) => agent.run(builder.body(body).map_err(|_| DeviceError::Invalid)?),
		None => agent.run(builder.body(()).map_err(|_| DeviceError::Invalid)?),
	}
	.map_err(failure)?;
	let status = response.status().as_u16();
	let headers: Vec<(String, String)> = response
		.headers()
		.iter()
		.filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
		.collect();
	let limit = if request.binary {
		HTTP_IMAGE_BYTES
	} else {
		HTTP_RESPONSE_BYTES
	};
	let body = response
		.body_mut()
		.with_config()
		.limit(limit as u64)
		.read_to_vec()
		.map_err(failure)?;

	if request.binary {
		return ServiceReply::image(status, body);
	}

	HttpResponse::new(status, headers, body).map(ServiceReply::Http)
}
