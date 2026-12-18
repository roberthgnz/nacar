//! Encrypted owner binding. A default build does not include the network provider.
use crate::vault::Res;
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use zeroize::Zeroize;

#[cfg(feature = "google")]
mod provider;
#[cfg(feature = "google")]
pub use provider::run;
pub const DISABLED: &str =
    "Esta bóveda necesita la versión con Google y el proyecto Firebase original.";
#[cfg(not(feature = "google"))]
pub fn run(_: Cancel, _: crate::preferences::Preferences) -> Res<Identity> {
    Err(DISABLED)
}

#[derive(Clone, Serialize, Deserialize, Zeroize)]
pub struct Identity {
    pub uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub email: String,
}
pub type Cancel = Arc<AtomicBool>;

pub struct Login {
    pub handle: Cancel,
    pub rid: u64,
}
impl Drop for Login {
    fn drop(&mut self) {
        self.handle.store(true, Ordering::SeqCst)
    }
}

pub struct Proof {
    pub user: Identity,
    pub created: Instant,
}
impl Proof {
    pub fn user(&self) -> Option<&Identity> {
        (self.created.elapsed() < Duration::from_secs(300)).then_some(&self.user)
    }
}
pub fn require(owner: Option<&Identity>, user: Option<&Identity>) -> Res<()> {
    if let Some(owner) = owner {
        let user = user.ok_or(if cfg!(feature = "google") {
            "Inicia sesión con Google antes de abrir esta bóveda."
        } else {
            DISABLED
        })?;
        // Older files lack a project ID. Require the original verified email as well.
        if owner.uid != user.uid
            || match &owner.project {
                Some(p) => user.project.as_ref() != Some(p),
                None => !owner.email.eq_ignore_ascii_case(&user.email),
            }
        {
            return Err("Esta cuenta de Google no corresponde a la bóveda. Cambia de cuenta.");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn match_by_uid() {
        let owner = Identity {
            uid: "a".into(),
            project: Some("example-project".into()),
            email: "example@example.com".into(),
        };
        let other = Identity {
            uid: "b".into(),
            project: owner.project.clone(),
            email: owner.email.clone(),
        };
        assert!(require(Some(&owner), None).is_err());
        assert!(require(Some(&owner), Some(&other)).is_err());
        assert!(require(Some(&owner), Some(&owner)).is_ok());
        assert!(require(None, None).is_ok());
        let foreign = Identity {
            project: Some("other-project".into()),
            ..owner.clone()
        };
        assert!(require(Some(&owner), Some(&foreign)).is_err());
    }
}
