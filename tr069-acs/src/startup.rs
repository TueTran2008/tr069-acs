use crate::{
    cwmp_msg::{CWMPMsg, Envelope},
    model::{device::Device, ModelManager},
    session::{
        consts::{SESSION_EXPIRE_TIME, SESSION_KEY},
        device_actor::DeviceActor,
        device_manager::{DeviceKey, DeviceSessionManager},
    },
};
use axum::{
    extract::State,
    http::{self, status::InvalidStatusCode},
    routing::post,
};
use axum::{response::IntoResponse, Router};
use kameo::actor::ActorRef;
use reqwest::StatusCode;
//use reqwest::StatusCode;
use std::sync::Arc;
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::trace::TraceLayer;
use tower_sessions::{cookie::time::Duration, Expiry, MemoryStore, Session, SessionManagerLayer};
//use tracing::instrument;
use tracing_log::log::info;
use uuid::Uuid;

const SESSION_ID: &str = "session_id";
// Global variable shared between thread and handler
#[derive(Clone)]
pub struct AppState {
    //app_session: Arc<RwLock<SessionList>>,
    //mm: ModelManager,
    device_manager: Arc<RwLock<DeviceSessionManager>>,
}

//#[cfg(feature = "server")]
pub async fn run(listener: TcpListener) {
    info!("Start the ModelManager");
    //let mm = ModelManager::new().await.unwrap();
    let state = AppState {
        //app_session: Arc::new(RwLock::new(SessionList::default())),
        device_manager: Arc::new(RwLock::new(DeviceSessionManager::new().await)),
    };
    let session_store = MemoryStore::default();
    let session_expire = Expiry::OnInactivity(Duration::seconds(SESSION_EXPIRE_TIME as i64));
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(false)
        .with_expiry(session_expire)
        .with_name(SESSION_KEY);

    let router = Router::new()
        .route("/", post(xml_request_handler))
        .layer(session_layer)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    axum::serve(listener, router).await.unwrap();
}

#[axum::debug_handler]
//#[instrument]
pub async fn xml_request_handler(
    State(state): State<AppState>,
    session: Session,
    payload: Envelope,
) -> impl IntoResponse {
    let session_id = session.get::<String>("session_id").await;
    let device: ActorRef<DeviceActor>;

    let key = match payload.get_msg_type() {
        Some(CWMPMsg::Inform(inform)) => {
            let device_key = DeviceKey::from_inform(inform);
            if let Some(device_key) = device_key {
                // Exptecting a session id
                device_key
            } else {
                let body = "Inform without identity";
                todo!("Implement a common return error for cwmp message");
                //return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
                //let response = axum::response::Response::builder()
                //    .status(http::status::StatusCode::BAD_REQUEST)
                //    .body(())
                //    .unwrap();
                //let response = (StatusCode::INTERNAL_SERVER_ERROR, body).into_response();
                //return response;
            }
        }
        // Not an Inform message, but has the cookies. Therefore, we can know device is in the
        // session
        _ => {
            let device_key_in_session = match session.get::<DeviceKey>(SESSION_ID).await {
                Ok(Some(key)) => key,
                Ok(None) => todo!("Implement return error"),
                Err(_) => {
                    tracing::warn!("Received RPC without Inform process");
                    todo!("Implement error return");
                }
            };
            device_key_in_session
        }
    };

    //match session_id {
    //    Ok(session_id) => {
    //        if let Some(session_id) = session_id {
    //            //todo!("Implement when session ID available");
    //            device = state.device_manager.read().await.get(&session_id).unwrap();
    //        } else {
    //            let new_session_id = Uuid::new_v4().to_string();
    //            let _get_id = session.insert("session_id", &new_session_id).await;
    //            {
    //                let mut manager = state.device_manager.write().await;
    //                manager.insert_session(new_session_id.clone());
    //            }
    //            tracing::debug!("Generate new session_id {:?}", new_session_id.to_string());
    //            device = state
    //                .device_manager
    //                .read()
    //                .await
    //                .get(&new_session_id)
    //                .unwrap();
    //        }
    //    }
    //
    //    Err(_e) => {
    //        todo!("Implement when cannot get the session with the Json and Store errors");
    //    }
    //}
    let xml = device.ask(payload).await.unwrap();
    info!("{:?}", xml);
    xml
}
