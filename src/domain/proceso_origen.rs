use serde::{Deserialize, Serialize};
use sqlx::error::BoxDynError;
use sqlx::postgres::{PgTypeInfo, PgValueRef};
use sqlx::{Decode, Postgres, Type};
use std::error::Error;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ProcesoOrigen {
    #[serde(rename = "api_recepcion")]
    ApiRecepcion,
    #[serde(rename = "worker_pgmq")]
    WorkerPgmq,
    #[serde(rename = "generador_xml")]
    GeneradorXml,
    #[serde(rename = "firma_digital_simulada")]
    FirmaDigitalSimulada,
    #[serde(rename = "envio_simulador_set")]
    EnvioSimuladorSet,
    #[serde(rename = "simulador_set_respuesta_200")]
    SimuladorSetRespuesta200,
    #[serde(rename = "simulador_set_rechazo_funcional")]
    SimuladorSetRechazoFuncional,
    #[serde(rename = "retry_handler")]
    RetryHandler,
    #[serde(rename = "dlq_handler")]
    DlqHandler,
}

impl ProcesoOrigen {
    pub const ALL: [ProcesoOrigen; 9] = [
        ProcesoOrigen::ApiRecepcion,
        ProcesoOrigen::WorkerPgmq,
        ProcesoOrigen::GeneradorXml,
        ProcesoOrigen::FirmaDigitalSimulada,
        ProcesoOrigen::EnvioSimuladorSet,
        ProcesoOrigen::SimuladorSetRespuesta200,
        ProcesoOrigen::SimuladorSetRechazoFuncional,
        ProcesoOrigen::RetryHandler,
        ProcesoOrigen::DlqHandler,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            ProcesoOrigen::ApiRecepcion => "api_recepcion",
            ProcesoOrigen::WorkerPgmq => "worker_pgmq",
            ProcesoOrigen::GeneradorXml => "generador_xml",
            ProcesoOrigen::FirmaDigitalSimulada => "firma_digital_simulada",
            ProcesoOrigen::EnvioSimuladorSet => "envio_simulador_set",
            ProcesoOrigen::SimuladorSetRespuesta200 => "simulador_set_respuesta_200",
            ProcesoOrigen::SimuladorSetRechazoFuncional => "simulador_set_rechazo_funcional",
            ProcesoOrigen::RetryHandler => "retry_handler",
            ProcesoOrigen::DlqHandler => "dlq_handler",
        }
    }
}

impl fmt::Display for ProcesoOrigen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidProcesoOrigen {
    value: String,
}

impl InvalidProcesoOrigen {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for InvalidProcesoOrigen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "proceso de origen no reconocido: {}", self.value)
    }
}

impl Error for InvalidProcesoOrigen {}

impl FromStr for ProcesoOrigen {
    type Err = InvalidProcesoOrigen;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "api_recepcion" => Ok(ProcesoOrigen::ApiRecepcion),
            "worker_pgmq" => Ok(ProcesoOrigen::WorkerPgmq),
            "generador_xml" => Ok(ProcesoOrigen::GeneradorXml),
            "firma_digital_simulada" => Ok(ProcesoOrigen::FirmaDigitalSimulada),
            "envio_simulador_set" => Ok(ProcesoOrigen::EnvioSimuladorSet),
            "simulador_set_respuesta_200" => Ok(ProcesoOrigen::SimuladorSetRespuesta200),
            "simulador_set_rechazo_funcional" => Ok(ProcesoOrigen::SimuladorSetRechazoFuncional),
            "retry_handler" => Ok(ProcesoOrigen::RetryHandler),
            "dlq_handler" => Ok(ProcesoOrigen::DlqHandler),
            other => Err(InvalidProcesoOrigen::new(other)),
        }
    }
}

impl TryFrom<String> for ProcesoOrigen {
    type Error = InvalidProcesoOrigen;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl Type<Postgres> for ProcesoOrigen {
    fn type_info() -> PgTypeInfo {
        <String as Type<Postgres>>::type_info()
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        <String as Type<Postgres>>::compatible(ty)
    }
}

impl<'r> Decode<'r, Postgres> for ProcesoOrigen {
    fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
        let raw = <String as Decode<Postgres>>::decode(value)?;
        raw.parse::<ProcesoOrigen>()
            .map_err(|err| Box::new(err) as BoxDynError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proceso_origen_contiene_exactamente_los_valores_oficiales() {
        let values: Vec<&str> = ProcesoOrigen::ALL
            .iter()
            .map(|item| item.as_str())
            .collect();

        assert_eq!(values.len(), 9);
        assert!(values.contains(&"api_recepcion"));
        assert!(values.contains(&"worker_pgmq"));
        assert!(values.contains(&"generador_xml"));
        assert!(values.contains(&"firma_digital_simulada"));
        assert!(values.contains(&"envio_simulador_set"));
        assert!(values.contains(&"simulador_set_respuesta_200"));
        assert!(values.contains(&"simulador_set_rechazo_funcional"));
        assert!(values.contains(&"retry_handler"));
        assert!(values.contains(&"dlq_handler"));
    }

    #[test]
    fn proceso_origen_no_contiene_valor_generico_invalido() {
        assert!(!ProcesoOrigen::ALL
            .iter()
            .any(|item| item.as_str() == "simulador_set_respuesta"));

        assert!("simulador_set_respuesta".parse::<ProcesoOrigen>().is_err());
    }

    #[test]
    fn proceso_origen_serializa_valores_oficiales() {
        assert_eq!(
            serde_json::to_string(&ProcesoOrigen::ApiRecepcion).unwrap(),
            "\"api_recepcion\""
        );
        assert_eq!(
            serde_json::to_string(&ProcesoOrigen::SimuladorSetRespuesta200).unwrap(),
            "\"simulador_set_respuesta_200\""
        );
        assert_eq!(
            serde_json::to_string(&ProcesoOrigen::SimuladorSetRechazoFuncional).unwrap(),
            "\"simulador_set_rechazo_funcional\""
        );
    }

    #[test]
    fn proceso_origen_deserializa_valores_oficiales() {
        let proceso: ProcesoOrigen = serde_json::from_str("\"worker_pgmq\"").unwrap();
        assert_eq!(proceso, ProcesoOrigen::WorkerPgmq);

        let proceso: ProcesoOrigen = serde_json::from_str("\"dlq_handler\"").unwrap();
        assert_eq!(proceso, ProcesoOrigen::DlqHandler);
    }

    #[test]
    fn proceso_origen_rechaza_valores_no_oficiales() {
        assert!("API_RECEPCION".parse::<ProcesoOrigen>().is_err());
        assert!("ApiRecepcion".parse::<ProcesoOrigen>().is_err());
        assert!("simulador_set_respuesta".parse::<ProcesoOrigen>().is_err());
    }
}
