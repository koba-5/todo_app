use crate::model::Error;
use crate::model::Error::{Unexpected, ValidationError};
use crate::utils::password::hash_password;
use sqlx::FromRow;

pub mod repository;

#[derive(FromRow)]
pub struct User {
    pub(crate) name: String,
    pub(crate) email: String,
    pub(crate) password_hash: String,
}

impl User {
    pub(crate) fn new(name: String, email: String, password: String) -> Result<Self, Error> {
        Self::validate_name(&name);
        Self::validate_email(&email);
        let password_hash = Self::convert_to_password_hash(&password)?;
        Ok(Self {
            name,
            email,
            password_hash,
        })
    }

    fn validate_name(value: &str) -> Result<(), Error> {
        if value.is_empty() {
            return Err(ValidationError("the 'name' is empty.".to_string()));
        }
        if value.chars().count() > 20 {
            return Err(ValidationError("the 'name' is too long.".to_string()));
        }

        Ok(())
    }

    fn validate_email(value: &str) -> Result<(), Error> {
        if value.is_empty() {
            return Err(ValidationError("the 'email' is empty.".to_string()));
        }
        if value.chars().count() > 20 {
            return Err(ValidationError("the 'email' is too long.".to_string()));
        }

        Ok(())
    }

    fn convert_to_password_hash(value: &str) -> Result<String, Error> {
        if value.is_empty() {
            return Err(ValidationError("the 'password' is empty.".to_string()));
        }
        if value.chars().count() > 20 {
            return Err(ValidationError("the 'password' is too long.".to_string()));
        }

        Ok(hash_password(value).map_err(|e| Unexpected(e.to_string()))?)
    }
}
