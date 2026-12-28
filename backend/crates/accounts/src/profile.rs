//! What a person says about themselves, and what they prefer.

use tickevents_audit::Changes;
use tickevents_core::{country::is_country, id::UserId};
use tickevents_tenancy::UserTx;

use crate::{AccountError, Accounts, Caller};

/// Languages the interface exists in.
const LANGUAGES: [&str; 1] = ["en"];

/// Everything a person may change about themselves directly. Their address needs
/// a confirmed link (`address.rs`).
#[derive(Debug, PartialEq, Eq)]
pub struct Profile {
    pub first_name: String,
    pub last_name: Option<String>,
    /// What others see instead of the names.
    pub display_name: Option<String>,
    /// A language of the interface. Nothing means: ask the browser.
    pub language: Option<String>,
    /// An IANA name.
    pub time_zone: Option<String>,
    pub country: Option<String>,
}

type Problem = (&'static str, &'static str);

pub(crate) fn required_name<'a>(
    field: &'static str,
    value: &'a str,
    longest: usize,
) -> Result<&'a str, Problem> {
    optional_name(field, Some(value), longest)?.ok_or((field, "REQUIRED"))
}

/// Blank counts as nothing.
pub(crate) fn optional_name<'a>(
    field: &'static str,
    value: Option<&'a str>,
    longest: usize,
) -> Result<Option<&'a str>, Problem> {
    let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if value.chars().count() > longest {
        Err((field, "TOO_LONG"))
    } else if value.contains(char::is_control) {
        Err((field, "NOT_VALID"))
    } else {
        Ok(Some(value))
    }
}

impl Profile {
    /// As it will be stored, or everything that is wrong with it.
    fn checked(&self) -> Result<Self, Vec<Problem>> {
        let first = required_name("firstName", &self.first_name, 200);
        let last = optional_name("lastName", self.last_name.as_deref(), 200);
        let display = optional_name("displayName", self.display_name.as_deref(), 200);
        let known = |field, value: &Option<String>, is_known: &dyn Fn(&str) -> bool| match value {
            Some(value) if !is_known(value) => Err((field, "NOT_VALID")),
            value => Ok(value.clone()),
        };
        let language = known("language", &self.language, &|one| LANGUAGES.contains(&one));
        // PostgreSQL knows the names. It cannot even be asked about some text.
        let time_zone = known("timeZone", &self.time_zone, &|one| {
            one.len() <= 64 && !one.contains(char::is_control)
        });
        let country = known("country", &self.country, &|one| is_country(one));
        match (first, last, display, language, time_zone, country) {
            (Ok(first), Ok(last), Ok(display), Ok(language), Ok(time_zone), Ok(country)) => {
                Ok(Self {
                    first_name: first.to_owned(),
                    last_name: last.map(str::to_owned),
                    display_name: display.map(str::to_owned),
                    language,
                    time_zone,
                    country,
                })
            }
            (first, last, display, language, time_zone, country) => Err([
                first.err(),
                last.err(),
                display.err(),
                language.err(),
                time_zone.err(),
                country.err(),
            ]
            .into_iter()
            .flatten()
            .collect()),
        }
    }

    /// Which fields differ. Their values are personal data and not recorded.
    fn changes(&self, old: &Self) -> Option<Changes> {
        let fields = [
            ("firstName", self.first_name != old.first_name),
            ("lastName", self.last_name != old.last_name),
            ("displayName", self.display_name != old.display_name),
            ("language", self.language != old.language),
            ("timeZone", self.time_zone != old.time_zone),
            ("country", self.country != old.country),
        ];
        let changed: Vec<_> = fields.iter().filter(|(_, changed)| *changed).collect();
        (!changed.is_empty()).then(|| {
            changed
                .into_iter()
                .fold(Changes::none(), |changes, (name, _)| changes.hidden(name))
        })
    }
}

impl Accounts {
    /// Replaces a person's details and preferences.
    pub async fn change_profile(
        &self,
        caller: &Caller,
        user: UserId,
        new: &Profile,
    ) -> Result<(), AccountError> {
        let new = new.checked().map_err(AccountError::Invalid)?;
        let mut tx = UserTx::begin(&self.pool, user).await?;
        let old = sqlx::query_as!(
            Profile,
            "SELECT first_name, last_name, display_name, language, time_zone, country
               FROM users WHERE id = $1 FOR UPDATE",
            user.0,
        )
        .fetch_optional(tx.connection())
        .await?
        .ok_or(AccountError::NotFound)?;
        let Some(changes) = new.changes(&old) else {
            return Ok(());
        };
        if let Some(zone) = &new.time_zone
            && new.time_zone != old.time_zone
        {
            let known = sqlx::query_scalar!(r#"SELECT is_time_zone($1) AS "known!""#, zone)
                .fetch_one(tx.connection())
                .await?;
            if !known {
                return Err(AccountError::Invalid(vec![("timeZone", "NOT_VALID")]));
            }
        }
        sqlx::query!(
            "UPDATE users SET first_name = $2, last_name = $3, display_name = $4,
                    language = $5, time_zone = $6, country = $7, updated_at = now()
              WHERE id = $1",
            user.0,
            new.first_name,
            new.last_name,
            new.display_name,
            new.language,
            new.time_zone,
            new.country,
        )
        .execute(tx.connection())
        .await?;
        self.note_changes(&mut tx, caller, "profile.changed", changes)
            .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_every_field_that_is_wrong() {
        let profile = Profile {
            first_name: "  ".to_owned(),
            last_name: Some("x".repeat(201)),
            display_name: Some("a\u{7}".to_owned()),
            language: Some("tlh".to_owned()),
            time_zone: Some("Africa/\0".to_owned()),
            country: Some("ke".to_owned()),
        };
        assert_eq!(
            profile.checked().unwrap_err(),
            [
                ("firstName", "REQUIRED"),
                ("lastName", "TOO_LONG"),
                ("displayName", "NOT_VALID"),
                ("language", "NOT_VALID"),
                ("timeZone", "NOT_VALID"),
                ("country", "NOT_VALID"),
            ]
        );
    }

    #[test]
    fn one_name_is_enough_and_blank_is_nothing() {
        let profile = Profile {
            first_name: " Sukarno ".to_owned(),
            last_name: Some(" ".to_owned()),
            display_name: None,
            language: Some("en".to_owned()),
            time_zone: None,
            country: Some("ID".to_owned()),
        };
        let checked = profile.checked().unwrap();
        assert_eq!(checked.first_name, "Sukarno");
        assert_eq!(checked.last_name, None);
        assert!(checked.changes(&checked).is_none());
    }
}
