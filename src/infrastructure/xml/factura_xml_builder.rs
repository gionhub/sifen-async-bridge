use chrono::{DateTime, SecondsFormat, Utc};
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Writer;
use rust_decimal::Decimal;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct FacturaXmlData {
    pub id_factura: i64,
    pub numero_factura: String,
    pub ruc_emisor: String,
    pub ruc_receptor: String,
    pub fecha_emision: DateTime<Utc>,
    pub monto_total: Decimal,
}

pub struct FacturaXmlBuilder;

impl FacturaXmlBuilder {
    pub fn build(data: &FacturaXmlData) -> Result<String, AppError> {
        let mut writer = Writer::new(Vec::new());

        writer
            .write_event(Event::Start(BytesStart::new("FacturaElectronicaSimulada")))
            .map_err(|_| AppError::XmlGenerationError)?;

        Self::write_text(&mut writer, "IdFactura", &data.id_factura.to_string())?;
        Self::write_text(&mut writer, "NumeroFactura", &data.numero_factura)?;
        Self::write_text(&mut writer, "RucEmisor", &data.ruc_emisor)?;
        Self::write_text(&mut writer, "RucReceptor", &data.ruc_receptor)?;
        Self::write_text(
            &mut writer,
            "FechaEmision",
            &data
                .fecha_emision
                .to_rfc3339_opts(SecondsFormat::Secs, true),
        )?;
        Self::write_text(&mut writer, "MontoTotal", &data.monto_total.to_string())?;

        writer
            .write_event(Event::End(BytesEnd::new("FacturaElectronicaSimulada")))
            .map_err(|_| AppError::XmlGenerationError)?;

        String::from_utf8(writer.into_inner()).map_err(|_| AppError::XmlGenerationError)
    }

    fn write_text(writer: &mut Writer<Vec<u8>>, tag: &str, value: &str) -> Result<(), AppError> {
        writer
            .write_event(Event::Start(BytesStart::new(tag)))
            .map_err(|_| AppError::XmlGenerationError)?;

        writer
            .write_event(Event::Text(BytesText::new(value)))
            .map_err(|_| AppError::XmlGenerationError)?;

        writer
            .write_event(Event::End(BytesEnd::new(tag)))
            .map_err(|_| AppError::XmlGenerationError)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use rust_decimal::Decimal;

    fn fixture() -> FacturaXmlData {
        FacturaXmlData {
            id_factura: 1001,
            numero_factura: "001-001-0000001".to_string(),
            ruc_emisor: "80000000-1".to_string(),
            ruc_receptor: "90000000-2".to_string(),
            fecha_emision: Utc.with_ymd_and_hms(2026, 6, 4, 10, 0, 0).unwrap(),
            monto_total: Decimal::new(150075, 2),
        }
    }

    #[test]
    fn xml_contiene_campos_minimos() {
        let xml = FacturaXmlBuilder::build(&fixture()).unwrap();

        assert!(xml.contains("<FacturaElectronicaSimulada>"));
        assert!(xml.contains("<IdFactura>1001</IdFactura>"));
        assert!(xml.contains("<NumeroFactura>001-001-0000001</NumeroFactura>"));
        assert!(xml.contains("<RucEmisor>80000000-1</RucEmisor>"));
        assert!(xml.contains("<RucReceptor>90000000-2</RucReceptor>"));
        assert!(xml.contains("<FechaEmision>2026-06-04T10:00:00Z</FechaEmision>"));
        assert!(xml.contains("<MontoTotal>1500.75</MontoTotal>"));
    }

    #[test]
    fn xml_es_deterministico_para_el_mismo_fixture() {
        let xml_1 = FacturaXmlBuilder::build(&fixture()).unwrap();
        let xml_2 = FacturaXmlBuilder::build(&fixture()).unwrap();

        assert_eq!(xml_1, xml_2);
    }

    #[test]
    fn xml_no_contiene_secretos() {
        let xml = FacturaXmlBuilder::build(&fixture()).unwrap();

        assert!(!xml.contains("DATABASE_URL"));
        assert!(!xml.contains("SIFEN_CERT_PASSWORD"));
        assert!(!xml.contains("changeit"));
        assert!(!xml.contains(".p12"));
        assert!(!xml.contains(".pfx"));
    }
}
