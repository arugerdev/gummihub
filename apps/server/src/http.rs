//! The community over HTTP. It says why something is refused, and never what broke inside.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use gummi_community::{Access, Call, CloudChange, Refusal, Refused, Submission};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::sync::Semaphore;

use crate::community::{Community, Outcome, Trouble, digest};
use crate::guard::Act;
use crate::store::Given;

const SHORT: usize = 32 * 1024;
/// Vercel does not take more than 4.5 MB.
const WITH_IMAGES: usize = 4_400_000;
/// A GummiPack, inside a JSON text.
const A_PACK: usize = 5 * 1024 * 1024 / 2;
/// Each password that is checked takes 19 MiB.
const PASSWORDS_AT_ONCE: usize = 4;
/// Each one can take several hundred MiB, in memory or in the temporary folder.
const FILES_AT_ONCE: usize = 1;

pub struct Server {
    pub community: Community,
    /// The version of GummiHub that the website offers. Without one, it says that there is none yet.
    pub app: Option<String>,
    /// Who answers for the network, and how to reach them, as the website says it.
    pub contact: Option<String>,
    /// The header where whoever receives the connections says who asks.
    pub client_header: Option<String>,
    /// What has to be said to ask for the work of each day.
    keep_secret: Option<String>,
    passwords: Semaphore,
    files: Semaphore,
}

/// The address of who asks, as it is counted.
#[derive(Clone)]
struct Client(String);

impl Server {
    pub fn new(
        community: Community,
        app: Option<String>,
        contact: Option<String>,
        client_header: Option<String>,
        keep_secret: Option<String>,
    ) -> Self {
        Self {
            community,
            app,
            contact,
            client_header,
            keep_secret,
            passwords: Semaphore::new(PASSWORDS_AT_ONCE),
            files: Semaphore::new(FILES_AT_ONCE),
        }
    }

    /// Only the last address: whoever asks can write the ones before.
    fn client(&self, headers: &HeaderMap, connected: Option<IpAddr>) -> Client {
        let said = self.client_header.as_ref().and_then(|name| {
            let last = headers.get_all(name).iter().next_back()?.to_str().ok()?;
            last.rsplit(',').next()?.trim().parse().ok()
        });
        let ip = said.or(connected).unwrap_or(Ipv4Addr::UNSPECIFIED.into());
        Client(match ip {
            IpAddr::V4(ip) => ip.to_string(),
            // A home has at least all of these.
            IpAddr::V6(ip) => {
                let [a, b, c, d, ..] = ip.segments();
                format!("{a:x}:{b:x}:{c:x}:{d:x}::")
            }
        })
    }
}

pub type Shared = State<Arc<Server>>;

pub fn router(server: Arc<Server>) -> Router {
    Router::new()
        .route("/v1", get(about))
        .route("/v1/account", post(account))
        .route("/v1/call", post(call))
        .route("/v1/packs/{code}", get(pack))
        .route("/v1/images/{id}", get(image))
        .route(
            "/v1/files/{version}",
            get(file).put(receive).post(check_file),
        )
        .route("/v1/cloud/{id}", get(saved))
        .route("/v1/keep", get(keep))
        .layer(DefaultBodyLimit::max(SHORT))
        .merge(
            Router::new()
                .route("/v1/publish", post(publish))
                .layer(DefaultBodyLimit::max(WITH_IMAGES)),
        )
        .merge(
            Router::new()
                .route("/v1/cloud", post(save))
                .layer(DefaultBodyLimit::max(A_PACK)),
        )
        .merge(crate::web::routes())
        .layer(from_fn_with_state(Arc::clone(&server), limit))
        .with_state(server)
}

async fn limit(State(server): Shared, mut request: Request, next: Next) -> Response {
    let connected = request.extensions().get::<ConnectInfo<SocketAddr>>();
    let connected = connected.map(|ConnectInfo(address)| address.ip());
    let client = server.client(request.headers(), connected);
    if let Err(refusal) = server.community.guard.ask(&client.0) {
        return refused(refusal);
    }
    request.extensions_mut().insert(client);
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    let kept = HeaderValue::from_static("no-store");
    headers.entry(header::CACHE_CONTROL).or_insert(kept);
    response
}

fn refused(refusal: Refusal) -> Response {
    let status = match refusal {
        Refusal::SignInNeeded => StatusCode::UNAUTHORIZED,
        Refusal::NotFound => StatusCode::NOT_FOUND,
        Refusal::NotAllowed | Refusal::Suspended | Refusal::Blocked => StatusCode::FORBIDDEN,
        Refusal::Changed => StatusCode::CONFLICT,
        Refusal::TooFast => StatusCode::TOO_MANY_REQUESTS,
        Refusal::Broken => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    };
    (status, axum::Json(Refused { refusal })).into_response()
}

fn token(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    value.strip_prefix("Bearer ").map(str::to_owned)
}

fn read<T: DeserializeOwned>(body: &[u8]) -> Outcome<T> {
    Ok(serde_json::from_slice(body).map_err(|_| Refusal::BadRequest)?)
}

/// The database and the passwords block, so they are kept apart from the connections.
async fn answer<T: IntoResponse + Send + 'static>(
    work: impl FnOnce() -> Outcome<T> + Send + 'static,
) -> Response {
    let result = tokio::task::spawn_blocking(work).await;
    match result {
        Ok(Ok(value)) => value.into_response(),
        Ok(Err(Trouble::Refused(refusal))) => refused(refusal),
        Ok(Err(trouble)) => {
            eprintln!("{trouble}");
            refused(Refusal::Broken)
        }
        Err(error) => {
            eprintln!("{error}");
            refused(Refusal::Broken)
        }
    }
}

#[derive(Serialize)]
struct About {
    service: &'static str,
    /// The last version of GummiHub, for those who have another.
    app: Option<String>,
}

async fn about(State(server): Shared) -> impl IntoResponse {
    axum::Json(About {
        service: "gumminet",
        app: server.app.clone(),
    })
}

async fn account(
    State(server): Shared,
    Extension(Client(client)): Extension<Client>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Ok(_turn) = server.passwords.acquire().await else {
        return refused(Refusal::Broken);
    };
    let server = Arc::clone(&server);
    answer(move || {
        let access: Access = read(&body)?;
        let act = match access {
            Access::Register { .. } => Some(Act::Register),
            Access::SignOut => None,
            _ => Some(Act::SignIn),
        };
        if let Some(act) = act {
            server.community.spend(act, &client)?;
        }
        let session = server
            .community
            .access(access, token(&headers).as_deref())?;
        Ok(axum::Json(session))
    })
    .await
}

async fn call(State(server): Shared, headers: HeaderMap, body: Bytes) -> Response {
    answer(move || {
        let call: Call = read(&body)?;
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        server.community.call(viewer.as_ref(), call).map(axum::Json)
    })
    .await
}

async fn publish(State(server): Shared, headers: HeaderMap, body: Bytes) -> Response {
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let viewer = viewer.ok_or(Refusal::SignInNeeded)?;
        let submission: Submission = read(&body)?;
        server
            .community
            .publish(&viewer, submission)
            .map(axum::Json)
    })
    .await
}

async fn save(State(server): Shared, headers: HeaderMap, body: Bytes) -> Response {
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let viewer = viewer.ok_or(Refusal::SignInNeeded)?;
        let change: CloudChange = read(&body)?;
        server.community.save(&viewer, &change).map(axum::Json)
    })
    .await
}

async fn saved(State(server): Shared, headers: HeaderMap, Path(id): Path<String>) -> Response {
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let viewer = viewer.ok_or(Refusal::SignInNeeded)?;
        server.community.saved(&viewer, &id).map(axum::Json)
    })
    .await
}

async fn pack(State(server): Shared, Path(code): Path<String>) -> Response {
    answer(move || server.community.pack(&code)).await
}

fn give(given: Given, kind: &'static str) -> Response {
    match given {
        Given::Bytes(bytes) => ([(header::CONTENT_TYPE, kind)], bytes).into_response(),
        Given::At(address) => (
            StatusCode::TEMPORARY_REDIRECT,
            [(header::LOCATION, address)],
        )
            .into_response(),
    }
}

async fn image(State(server): Shared, headers: HeaderMap, Path(id): Path<i64>) -> Response {
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let given = server.community.image(viewer.as_ref(), id)?;
        Ok(give(given, "image/webp"))
    })
    .await
}

async fn file(State(server): Shared, headers: HeaderMap, Path(version): Path<i64>) -> Response {
    let Ok(_turn) = server.files.acquire().await else {
        return refused(Refusal::Broken);
    };
    let server = Arc::clone(&server);
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let given = server.community.file(viewer.as_ref(), version)?;
        Ok(give(given, "application/octet-stream"))
    })
    .await
}

/// It is known who sends it and how much before reading any of it.
async fn receive(
    State(server): Shared,
    headers: HeaderMap,
    Path(version): Path<i64>,
    body: Body,
) -> Response {
    let Ok(_turn) = server.files.acquire().await else {
        return refused(Refusal::Broken);
    };
    let asked = Arc::clone(&server);
    let expected = tokio::task::spawn_blocking(move || {
        let viewer = asked.community.viewer(token(&headers).as_deref())?;
        let viewer = viewer.ok_or(Refusal::SignInNeeded)?;
        let size = asked.community.expects(&viewer, version)?;
        Ok::<_, Trouble>((viewer, size))
    });
    let (viewer, size) = match expected.await {
        Ok(Ok(expected)) => expected,
        failed => return answer(move || failed.map_err(crate::community::other)?.map(drop)).await,
    };
    let Ok(bytes) = to_bytes(body, size as usize).await else {
        return refused(Refusal::FileDiffers);
    };
    let server = Arc::clone(&server);
    answer(move || server.community.receive(&viewer, version, &bytes)).await
}

async fn check_file(
    State(server): Shared,
    headers: HeaderMap,
    Path(version): Path<i64>,
) -> Response {
    let Ok(_turn) = server.files.acquire().await else {
        return refused(Refusal::Broken);
    };
    let server = Arc::clone(&server);
    answer(move || {
        let viewer = server.community.viewer(token(&headers).as_deref())?;
        let viewer = viewer.ok_or(Refusal::SignInNeeded)?;
        server.community.check_file(&viewer, version)
    })
    .await
}

/// Whoever hosts this asks for it each day. Without a secret it cannot be asked for.
async fn keep(State(server): Shared, headers: HeaderMap) -> Response {
    let said = token(&headers).map(|said| digest(&said));
    let secret = server.keep_secret.as_deref().map(digest);
    if secret.is_none() || said != secret {
        return refused(Refusal::NotFound);
    }
    answer(move || server.community.keep()).await
}
