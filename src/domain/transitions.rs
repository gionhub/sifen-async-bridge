use super::EstadoFactura;
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidStateTransition {
    pub from: EstadoFactura,
    pub to: EstadoFactura,
}

impl InvalidStateTransition {
    pub const fn new(from: EstadoFactura, to: EstadoFactura) -> Self {
        Self { from, to }
    }
}

impl fmt::Display for InvalidStateTransition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "transicion de estado no permitida: {} -> {}",
            self.from, self.to
        )
    }
}

impl Error for InvalidStateTransition {}

pub const fn is_valid_transition(from: EstadoFactura, to: EstadoFactura) -> bool {
    matches!(
        (from, to),
        (EstadoFactura::Recibida, EstadoFactura::EnProcesoFirma)
            | (EstadoFactura::EnProcesoFirma, EstadoFactura::Firmada)
            | (EstadoFactura::EnProcesoFirma, EstadoFactura::Error)
            | (EstadoFactura::Firmada, EstadoFactura::EnviadaSET)
            | (EstadoFactura::Firmada, EstadoFactura::Error)
            | (EstadoFactura::EnviadaSET, EstadoFactura::Aprobada)
            | (EstadoFactura::EnviadaSET, EstadoFactura::Rechazada)
            | (EstadoFactura::EnviadaSET, EstadoFactura::Error)
    )
}

pub fn ensure_valid_transition(
    from: EstadoFactura,
    to: EstadoFactura,
) -> Result<(), InvalidStateTransition> {
    if is_valid_transition(from, to) {
        Ok(())
    } else {
        Err(InvalidStateTransition::new(from, to))
    }
}

pub fn allowed_next_states(from: EstadoFactura) -> &'static [EstadoFactura] {
    match from {
        EstadoFactura::Recibida => &[EstadoFactura::EnProcesoFirma],
        EstadoFactura::EnProcesoFirma => &[EstadoFactura::Firmada, EstadoFactura::Error],
        EstadoFactura::Firmada => &[EstadoFactura::EnviadaSET, EstadoFactura::Error],
        EstadoFactura::EnviadaSET => &[
            EstadoFactura::Aprobada,
            EstadoFactura::Rechazada,
            EstadoFactura::Error,
        ],
        EstadoFactura::Aprobada | EstadoFactura::Rechazada | EstadoFactura::Error => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permite_transiciones_oficiales() {
        let validas = [
            (EstadoFactura::Recibida, EstadoFactura::EnProcesoFirma),
            (EstadoFactura::EnProcesoFirma, EstadoFactura::Firmada),
            (EstadoFactura::EnProcesoFirma, EstadoFactura::Error),
            (EstadoFactura::Firmada, EstadoFactura::EnviadaSET),
            (EstadoFactura::Firmada, EstadoFactura::Error),
            (EstadoFactura::EnviadaSET, EstadoFactura::Aprobada),
            (EstadoFactura::EnviadaSET, EstadoFactura::Rechazada),
            (EstadoFactura::EnviadaSET, EstadoFactura::Error),
        ];

        for (from, to) in validas {
            assert!(
                is_valid_transition(from, to),
                "debia permitir {from} -> {to}"
            );
            assert!(ensure_valid_transition(from, to).is_ok());
        }
    }

    #[test]
    fn rechaza_recibida_directo_a_aprobada() {
        assert!(!is_valid_transition(
            EstadoFactura::Recibida,
            EstadoFactura::Aprobada
        ));
        assert!(ensure_valid_transition(EstadoFactura::Recibida, EstadoFactura::Aprobada).is_err());
    }

    #[test]
    fn rechaza_transiciones_no_oficiales() {
        let invalidas = [
            (EstadoFactura::Recibida, EstadoFactura::Recibida),
            (EstadoFactura::Recibida, EstadoFactura::Firmada),
            (EstadoFactura::Recibida, EstadoFactura::EnviadaSET),
            (EstadoFactura::EnProcesoFirma, EstadoFactura::EnviadaSET),
            (EstadoFactura::Firmada, EstadoFactura::Aprobada),
            (EstadoFactura::EnviadaSET, EstadoFactura::Firmada),
        ];

        for (from, to) in invalidas {
            assert!(
                !is_valid_transition(from, to),
                "debia rechazar {from} -> {to}"
            );
        }
    }

    #[test]
    fn bloquea_estados_terminales() {
        for terminal in [
            EstadoFactura::Aprobada,
            EstadoFactura::Rechazada,
            EstadoFactura::Error,
        ] {
            assert!(terminal.is_terminal());
            assert!(allowed_next_states(terminal).is_empty());

            for target in EstadoFactura::ALL {
                assert!(
                    !is_valid_transition(terminal, target),
                    "estado terminal no debe permitir {terminal} -> {target}"
                );
            }
        }
    }

    #[test]
    fn allowed_next_states_devuelve_matriz_oficial() {
        assert_eq!(
            allowed_next_states(EstadoFactura::Recibida),
            &[EstadoFactura::EnProcesoFirma]
        );
        assert_eq!(
            allowed_next_states(EstadoFactura::EnviadaSET),
            &[
                EstadoFactura::Aprobada,
                EstadoFactura::Rechazada,
                EstadoFactura::Error
            ]
        );
    }
}
