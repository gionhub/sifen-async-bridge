use std::fs;
use std::path::PathBuf;

use sha2::{Digest, Sha256};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct XadesSimulatedSignerConfig {
    pub cert_path: PathBuf,
    pub cert_password: String,
}

pub struct XadesSimulatedSigner {
    config: XadesSimulatedSignerConfig,
}

impl XadesSimulatedSigner {
    pub fn new(config: XadesSimulatedSignerConfig) -> Self {
        Self { config }
    }

    pub fn sign(&self, xml: &str) -> Result<String, AppError> {
        if xml.trim().is_empty() {
            return Err(AppError::SigningError);
        }

        if self.config.cert_password.trim().is_empty() {
            return Err(AppError::ConfigError(
                "La configuracion de firma simulada no esta completa.".to_string(),
            ));
        }

        let cert_bytes = fs::read(&self.config.cert_path).map_err(|_| AppError::SigningError)?;

        let mut hasher = Sha256::new();
        hasher.update(xml.as_bytes());
        hasher.update(&cert_bytes);

        let digest = hex::encode(hasher.finalize());

        Ok(format!(
            r#"{xml}<FirmaDigitalSimulada algoritmo="SHA256-RSA" tipo="XAdES-BES-SIMULADA"><DigestValue>{digest}</DigestValue></FirmaDigitalSimulada>"#
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn fake_cert_file() -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(b"certificado-local-de-prueba-no-productivo")
            .unwrap();
        file
    }

    #[test]
    fn firma_simulada_agrega_marca_esperada() {
        let cert = fake_cert_file();

        let signer = XadesSimulatedSigner::new(XadesSimulatedSignerConfig {
            cert_path: cert.path().to_path_buf(),
            cert_password: "changeit".to_string(),
        });

        let firmado = signer
            .sign("<FacturaElectronicaSimulada></FacturaElectronicaSimulada>")
            .unwrap();

        assert!(firmado.contains("FirmaDigitalSimulada"));
        assert!(firmado.contains("SHA256-RSA"));
        assert!(firmado.contains("XAdES-BES-SIMULADA"));
        assert!(firmado.contains("DigestValue"));
    }

    #[test]
    fn certificado_faltante_retorna_error_controlado() {
        let signer = XadesSimulatedSigner::new(XadesSimulatedSignerConfig {
            cert_path: PathBuf::from("./certs/no_existe.p12"),
            cert_password: "changeit".to_string(),
        });

        let err = signer
            .sign("<FacturaElectronicaSimulada></FacturaElectronicaSimulada>")
            .unwrap_err();

        let error_text = format!("{err:?}");

        assert!(!error_text.contains("changeit"));
        assert!(!error_text.contains("DATABASE_URL"));
    }

    #[test]
    fn password_vacio_retorna_error_controlado_sin_exponer_secretos() {
        let cert = fake_cert_file();

        let signer = XadesSimulatedSigner::new(XadesSimulatedSignerConfig {
            cert_path: cert.path().to_path_buf(),
            cert_password: "".to_string(),
        });

        let err = signer
            .sign("<FacturaElectronicaSimulada></FacturaElectronicaSimulada>")
            .unwrap_err();

        let error_text = format!("{err:?}");

        assert!(!error_text.contains("SIFEN_CERT_PASSWORD"));
        assert!(!error_text.contains("DATABASE_URL"));
    }
}
