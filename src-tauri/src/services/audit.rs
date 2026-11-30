//! Trail de auditoría local: eventos encadenados por hash (no es certificación AEAT).
//!
//! Cada evento guarda `payload_hash` + `previous_hash` opcional; `chain_hash()` fija el eslabón
//! para detectar manipulación en el historial de emisión/anulación.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::OnceLock;
use uuid::Uuid;

/// Actor de auditoría: `usuario@equipo` del sistema operativo, leído en el backend.
/// Nunca viene de la interfaz.
// shortcut: variables de entorno del proceso; pasar a la API del SO si hace falta resistir a quien lanza la app con otro entorno.
pub fn system_actor() -> String {
    static ACTOR: OnceLock<String> = OnceLock::new();
    ACTOR
        .get_or_init(|| {
            let env = |names: &[&str]| {
                names
                    .iter()
                    .find_map(|name| std::env::var(name).ok())
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
            };
            let user = env(&["USERNAME", "USER", "LOGNAME"]);
            let host = env(&["COMPUTERNAME", "HOSTNAME"]).or_else(|| {
                std::fs::read_to_string("/etc/hostname")
                    .ok()
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
            });
            format!(
                "{}@{}",
                user.as_deref().unwrap_or("desconocido"),
                host.as_deref().unwrap_or("desconocido")
            )
        })
        .clone()
}

/// Evento inmutable de auditoría (factura emitida/anulada, actor, hashes).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub action: String,
    pub actor: String,
    pub occurred_at: String,
    pub payload_hash: String,
    pub previous_hash: Option<String>,
}

impl AuditEvent {
    /// Alta de evento `invoice_issued` con UUID y timestamp UTC.
    pub fn invoice_issued(
        entity_id: String,
        actor: String,
        payload_hash: String,
        previous_hash: Option<String>,
    ) -> Self {
        Self::invoice_event(
            "invoice_issued",
            entity_id,
            actor,
            payload_hash,
            previous_hash,
        )
    }

    /// Alta de evento `invoice_voided` (misma forma de encadenado que issued).
    pub fn invoice_voided(
        entity_id: String,
        actor: String,
        payload_hash: String,
        previous_hash: Option<String>,
    ) -> Self {
        Self::invoice_event(
            "invoice_voided",
            entity_id,
            actor,
            payload_hash,
            previous_hash,
        )
    }

    fn invoice_event(
        action: &str,
        entity_id: String,
        actor: String,
        payload_hash: String,
        previous_hash: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            entity_type: "invoice".to_string(),
            entity_id,
            action: action.to_string(),
            actor,
            occurred_at: Utc::now().to_rfc3339(),
            payload_hash,
            previous_hash,
        }
    }

    /// Evento de gestión sin efecto fiscal (plantillas recurrentes, borradores generados).
    pub fn operational(
        entity_type: &str,
        entity_id: &str,
        action: &str,
        payload_hash: String,
        previous_hash: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            entity_type: entity_type.to_string(),
            entity_id: entity_id.to_string(),
            action: action.to_string(),
            actor: system_actor(),
            occurred_at: Utc::now().to_rfc3339(),
            payload_hash,
            previous_hash,
        }
    }

    /// SHA-256 del contenido del evento + previous_hash (eslabón de la trail).
    pub fn chain_hash(&self) -> String {
        // Formato congelado: cambiar campos u orden rompe la verificación de todas las cadenas guardadas.
        let mut hasher = Sha256::new();
        hasher.update(self.entity_type.as_bytes());
        hasher.update(self.entity_id.as_bytes());
        hasher.update(self.action.as_bytes());
        hasher.update(self.actor.as_bytes());
        hasher.update(self.occurred_at.as_bytes());
        hasher.update(self.payload_hash.as_bytes());
        if let Some(previous_hash) = &self.previous_hash {
            hasher.update(previous_hash.as_bytes());
        }
        fiscal_contract::to_hex(&hasher.finalize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_hash_changes_when_previous_hash_changes() {
        let first = AuditEvent::invoice_issued(
            "invoice-1".to_string(),
            "tester".to_string(),
            "payload-hash".to_string(),
            None,
        );
        let second = AuditEvent::invoice_issued(
            "invoice-1".to_string(),
            "tester".to_string(),
            "payload-hash".to_string(),
            Some("previous".to_string()),
        );

        assert_ne!(first.chain_hash(), second.chain_hash());
    }

    #[test]
    fn system_actor_is_user_at_host_and_stable() {
        let actor = system_actor();
        let (user, host) = actor.split_once('@').expect("usuario@equipo");
        assert!(!user.is_empty() && !host.is_empty());
        assert_eq!(actor, system_actor());
        let event = AuditEvent::operational("company", "c1", "company_created", "h".into(), None);
        assert_eq!(event.actor, actor);
    }
}
