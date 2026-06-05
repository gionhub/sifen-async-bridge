use std::net::SocketAddr;
use std::time::Duration;

use axum::{routing::post, Router};
use sifen_async_bridge::infrastructure::http::sifen_simulator_client::{
    SifenSimulatorClient, SimulatorOutcome, SimulatorRequest,
};
use tokio::net::TcpListener;
use tokio::time::sleep;
use uuid::Uuid;

async fn start_test_server(status: axum::http::StatusCode) -> String {
    let app = Router::new().route(
        "/recepcion",
        post(move || async move {
            (
                status,
                axum::Json(serde_json::json!({
                    "status": status.as_u16().to_string(),
                    "message": "respuesta simulada desde test"
                })),
            )
        }),
    );

    spawn_router(app).await
}

async fn start_timeout_test_server() -> String {
    let app = Router::new().route(
        "/recepcion",
        post(|| async move {
            sleep(Duration::from_secs(2)).await;

            (
                axum::http::StatusCode::OK,
                axum::Json(serde_json::json!({
                    "status": "late",
                    "message": "respuesta tardia desde test"
                })),
            )
        }),
    );

    spawn_router(app).await
}

async fn spawn_router(app: Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener local de test disponible");

    let addr: SocketAddr = listener
        .local_addr()
        .expect("direccion local del listener disponible");

    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("servidor de test finalizado correctamente");
    });

    format!("http://{addr}/recepcion")
}

fn request_fixture() -> SimulatorRequest {
    SimulatorRequest {
        factura_id: 1,
        trace_id: Uuid::parse_str("00000000-0000-4000-8000-000000000001")
            .expect("uuid fixture valido"),
        xml_firmado: "<xml>firmado</xml>".to_string(),
    }
}

#[tokio::test]
async fn simulator_success_retorna_accepted() {
    let url = start_test_server(axum::http::StatusCode::OK).await;
    let client = SifenSimulatorClient::new(url, 5).expect("cliente valido");

    let outcome = client
        .enviar_xml_firmado(request_fixture(), request_fixture().trace_id)
        .await
        .expect("envio exitoso");

    assert_eq!(outcome, SimulatorOutcome::Accepted);
}

#[tokio::test]
async fn simulator_reject_400_retorna_rejected() {
    let url = start_test_server(axum::http::StatusCode::BAD_REQUEST).await;
    let client = SifenSimulatorClient::new(url, 5).expect("cliente valido");

    let outcome = client
        .enviar_xml_firmado(request_fixture(), request_fixture().trace_id)
        .await
        .expect("envio exitoso");

    assert_eq!(
        outcome,
        SimulatorOutcome::Rejected {
            status: 400,
            reason: "simulator_functional_rejection".to_string()
        }
    );
}

#[tokio::test]
async fn simulator_reject_422_retorna_rejected() {
    let url = start_test_server(axum::http::StatusCode::UNPROCESSABLE_ENTITY).await;
    let client = SifenSimulatorClient::new(url, 5).expect("cliente valido");

    let outcome = client
        .enviar_xml_firmado(request_fixture(), request_fixture().trace_id)
        .await
        .expect("envio exitoso");

    assert_eq!(
        outcome,
        SimulatorOutcome::Rejected {
            status: 422,
            reason: "simulator_functional_rejection".to_string()
        }
    );
}

#[tokio::test]
async fn simulator_error_500_retorna_technical_failure() {
    let url = start_test_server(axum::http::StatusCode::INTERNAL_SERVER_ERROR).await;
    let client = SifenSimulatorClient::new(url, 5).expect("cliente valido");

    let outcome = client
        .enviar_xml_firmado(request_fixture(), request_fixture().trace_id)
        .await
        .expect("envio exitoso");

    assert_eq!(
        outcome,
        SimulatorOutcome::TechnicalFailure {
            reason: "simulator_server_error".to_string()
        }
    );
}

#[tokio::test]
async fn simulator_timeout_retorna_technical_failure() {
    let url = start_timeout_test_server().await;
    let client = SifenSimulatorClient::new(url, 1).expect("cliente valido");

    let outcome = client
        .enviar_xml_firmado(request_fixture(), request_fixture().trace_id)
        .await
        .expect("timeout mapeado como fallo tecnico controlado");

    assert_eq!(
        outcome,
        SimulatorOutcome::TechnicalFailure {
            reason: "simulator_timeout".to_string()
        }
    );
}
