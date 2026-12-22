use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("schéma {0} refusé : seul le schéma 1 est connu")]
    UnknownSchema(u32),
    #[error("manifeste refusé : {0}")]
    Manifest(String),
    #[error("profil introuvable : {0}")]
    ProfileNotFound(String),
    #[error("le profil {0} existe déjà")]
    ProfileExists(String),
    #[error("parent introuvable : {0}")]
    MissingParent(String),
    #[error("cycle d'héritage : {0}")]
    Cycle(String),
    #[error("base locale refusée : {0}")]
    Database(String),
    #[error("entrée/sortie : {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, Error>;
