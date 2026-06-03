use serde::{Deserialize, Serialize};
use sqlx::error::BoxDynError;
use sqlx::postgres::{PgTypeInfo, PgValueRef};
use sqlx::{Decode, Postgres, Type};
use std::error::Error;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EstadoFactura {
    #[serde(rename = "Recibida")]
    Recibida,
    #[serde(rename = "EnProcesoFirma")]
    EnProcesoFirma,
    #[serde(rename = "Firmada")]
    Firmada,
    #[serde(rename = "EnviadaSET")]
    EnviadaSET,
    #[serde(rename = "Aprobada")]
    Aprobada,
    #[serde(rename = "Rechazada")]
    Rechazada,
    #[serde(rename = "Error")]
    Error,
}

impl EstadoFactura {
    pub const ALL: [EstadoFactura; 7] = [
        EstadoFactura::Recibida,
        EstadoFactura::EnProcesoFirma,
        EstadoFactura::Firmada,
        EstadoFactura::EnviadaSET,
        EstadoFactura::Aprobada,
        EstadoFactura::Rechazada,
        EstadoFactura::Error,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            EstadoFactura::Recibida => "Recibida",
            EstadoFactura::EnProcesoFirma => "EnProcesoFirma",
            EstadoFactura::Firmada => "Firmada",
            EstadoFactura::EnviadaSET => "EnviadaSET",
            EstadoFactura::Aprobada => "Aprobada",
            EstadoFactura::Rechazada => "Rechazada",
            EstadoFactura::Error => "Error",
        }
    }

    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            EstadoFactura::Aprobada | EstadoFactura::Rechazada | EstadoFactura::Error
        )
    }
}

impl fmt::Display for EstadoFactura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidEstadoFactura {
    value: String,
}

impl InvalidEstadoFactura {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for InvalidEstadoFactura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "estado de factura no reconocido: {}", self.value)
    }
}

impl Error for InvalidEstadoFactura {}

impl FromStr for EstadoFactura {
    type Err = InvalidEstadoFactura;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Recibida" => Ok(EstadoFactura::Recibida),
            "EnProcesoFirma" => Ok(EstadoFactura::EnProcesoFirma),
            "Firmada" => Ok(EstadoFactura::Firmada),
            "EnviadaSET" => Ok(EstadoFactura::EnviadaSET),
            "Aprobada" => Ok(EstadoFactura::Aprobada),
            "Rechazada" => Ok(EstadoFactura::Rechazada),
            "Error" => Ok(EstadoFactura::Error),
            other => Err(InvalidEstadoFactura::new(other)),
        }
    }
}

impl TryFrom<String> for EstadoFactura {
    type Error = InvalidEstadoFactura;

    fn try_from(value: String) -> Result<Self, InvalidEstadoFactura> {
        value.parse()
    }
}

impl Type<Postgres> for EstadoFactura {
    fn type_info() -> PgTypeInfo {
        <String as Type<Postgres>>::type_info()
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        <String as Type<Postgres>>::compatible(ty)
    }
}

impl<'r> Decode<'r, Postgres> for EstadoFactura {
    fn decode(value: PgValueRef<'r>) -> Result<Self, BoxDynError> {
        let raw = <String as Decode<Postgres>>::decode(value)?;
        raw.parse::<EstadoFactura>()
            .map_err(|err| Box::new(err) as BoxDynError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_factura_serializa_valores_oficiales() {
        assert_eq!(
            serde_json::to_string(&EstadoFactura::Recibida).unwrap(),
            "\"Recibida\""
        );
        assert_eq!(
            serde_json::to_string(&EstadoFactura::EnProcesoFirma).unwrap(),
            "\"EnProcesoFirma\""
        );
        assert_eq!(
            serde_json::to_string(&EstadoFactura::EnviadaSET).unwrap(),
            "\"EnviadaSET\""
        );
    }

    #[test]
    fn estado_factura_deserializa_valores_oficiales() {
        let estado: EstadoFactura = serde_json::from_str("\"Aprobada\"").unwrap();
        assert_eq!(estado, EstadoFactura::Aprobada);

        let estado: EstadoFactura = serde_json::from_str("\"Rechazada\"").unwrap();
        assert_eq!(estado, EstadoFactura::Rechazada);
    }

    #[test]
    fn estado_factura_rechaza_valores_no_oficiales() {
        assert!("Procesada".parse::<EstadoFactura>().is_err());
        assert!("APROBADA".parse::<EstadoFactura>().is_err());
        assert!("enviada_set".parse::<EstadoFactura>().is_err());
    }

    #[test]
    fn estados_terminales_son_los_aprobados() {
        assert!(EstadoFactura::Aprobada.is_terminal());
        assert!(EstadoFactura::Rechazada.is_terminal());
        assert!(EstadoFactura::Error.is_terminal());

        assert!(!EstadoFactura::Recibida.is_terminal());
        assert!(!EstadoFactura::EnProcesoFirma.is_terminal());
        assert!(!EstadoFactura::Firmada.is_terminal());
        assert!(!EstadoFactura::EnviadaSET.is_terminal());
    }
}
