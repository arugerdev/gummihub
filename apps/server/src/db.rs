//! The connection with PostgreSQL. Each request works inside one transaction.

use std::cell::RefCell;
use std::net::IpAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use postgres::config::{Host, SslMode};
use postgres::error::SqlState;
use postgres::types::private::BytesMut;
use postgres::types::{IsNull, ToSql, Type, to_sql_checked};
use postgres::{Client, Config, NoTls};
use rustls::{ClientConfig, RootCertStore};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::community::{Outcome, Trouble, other};

/// Connections that wait open for the next request.
const IDLE: usize = 4;
/// Nobody holds the others for longer: whoever hosts this can freeze it halfway.
const LIMITS: &str = "SET LOCAL statement_timeout = '30s';
    SET LOCAL idle_in_transaction_session_timeout = '30s';";

#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Int(i64),
    Bool(bool),
    Text(String),
    Bytes(Vec<u8>),
}

impl Value {
    fn kind(&self) -> Type {
        match self {
            Self::Null => Type::UNKNOWN,
            Self::Int(_) => Type::INT8,
            Self::Bool(_) => Type::BOOL,
            Self::Text(_) => Type::TEXT,
            Self::Bytes(_) => Type::BYTEA,
        }
    }
}

impl ToSql for Value {
    fn to_sql(
        &self,
        kind: &Type,
        out: &mut BytesMut,
    ) -> Result<IsNull, Box<dyn std::error::Error + Sync + Send>> {
        match self {
            Self::Null => Ok(IsNull::Yes),
            Self::Int(value) => value.to_sql(kind, out),
            Self::Bool(value) => value.to_sql(kind, out),
            Self::Text(value) => value.to_sql(kind, out),
            Self::Bytes(value) => value.to_sql(kind, out),
        }
    }

    /// It is always sent as what it is.
    fn accepts(_: &Type) -> bool {
        true
    }

    to_sql_checked!();
}

macro_rules! value_from {
    ($($from:ty => |$value:ident| $made:expr;)*) => {
        $(impl From<$from> for Value {
            fn from($value: $from) -> Self {
                $made
            }
        })*
    };
}

value_from! {
    i64 => |value| Self::Int(value);
    &i64 => |value| Self::Int(*value);
    u32 => |value| Self::Int(value.into());
    u8 => |value| Self::Int(value.into());
    usize => |value| Self::Int(value as i64);
    bool => |value| Self::Bool(value);
    &str => |value| Self::Text(value.into());
    &String => |value| Self::Text(value.clone());
    String => |value| Self::Text(value);
    Vec<u8> => |value| Self::Bytes(value);
    &Vec<u8> => |value| Self::Bytes(value.clone());
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Null, Into::into)
    }
}

impl From<&Option<String>> for Value {
    fn from(value: &Option<String>) -> Self {
        value.as_deref().into()
    }
}

macro_rules! values {
    ($($value:expr),* $(,)?) => { [$($crate::db::Value::from($value)),*] };
}
pub(crate) use values;

/// An enum of the protocol, kept with the same name that it is sent with.
pub struct Word<T>(pub T);

impl<T: Serialize> From<Word<T>> for Value {
    fn from(word: Word<T>) -> Self {
        match serde_json::to_value(&word.0) {
            Ok(serde_json::Value::String(name)) => Self::Text(name),
            Ok(other) => Self::Text(other.to_string()),
            // The columns where they go do not take it.
            Err(_) => Self::Null,
        }
    }
}

pub trait Column: Sized {
    fn read(row: &postgres::Row, index: usize) -> Outcome<Self>;
}

macro_rules! columns {
    ($($kind:ty),*) => {
        $(impl Column for $kind {
            fn read(row: &postgres::Row, index: usize) -> Outcome<Self> {
                Ok(row.try_get(index)?)
            }
        }
        impl Column for Option<$kind> {
            fn read(row: &postgres::Row, index: usize) -> Outcome<Self> {
                Ok(row.try_get(index)?)
            }
        })*
    };
}
columns!(i64, bool, f64, String, Vec<u8>);

macro_rules! smaller {
    ($($kind:ty),*) => {
        $(impl Column for $kind {
            fn read(row: &postgres::Row, index: usize) -> Outcome<Self> {
                i64::read(row, index)?.try_into().map_err(other)
            }
        }
        impl Column for Option<$kind> {
            fn read(row: &postgres::Row, index: usize) -> Outcome<Self> {
                let value = Option::<i64>::read(row, index)?;
                value.map(TryInto::try_into).transpose().map_err(other)
            }
        })*
    };
}
smaller!(u32, u8);

impl<T: DeserializeOwned> Column for Word<T> {
    fn read(row: &postgres::Row, index: usize) -> Outcome<Self> {
        let text = String::read(row, index)?;
        let value = serde_json::from_value(text.as_str().into());
        let value = value.or_else(|_| serde_json::from_str(&text));
        value.map(Self).map_err(other)
    }
}

pub struct Row<'a>(pub &'a postgres::Row);

impl Row<'_> {
    pub fn get<T: Column>(&self, index: usize) -> Outcome<T> {
        T::read(self.0, index)
    }
}

/// A transaction that has begun.
pub struct Db {
    client: RefCell<Client>,
}

impl Db {
    fn rows(&self, query: &str, values: &[Value]) -> Outcome<Vec<postgres::Row>> {
        let values: Vec<(&(dyn ToSql + Sync), Type)> = values
            .iter()
            .map(|value| (value as &(dyn ToSql + Sync), value.kind()))
            .collect();
        Ok(self.client.borrow_mut().query_typed(query, &values)?)
    }

    pub fn all<T>(
        &self,
        query: &str,
        values: &[Value],
        mut read: impl FnMut(&Row<'_>) -> Outcome<T>,
    ) -> Outcome<Vec<T>> {
        let rows = self.rows(query, values)?;
        rows.iter().map(|row| read(&Row(row))).collect()
    }

    pub fn first<T>(
        &self,
        query: &str,
        values: &[Value],
        read: impl FnOnce(&Row<'_>) -> Outcome<T>,
    ) -> Outcome<Option<T>> {
        let rows = self.rows(query, values)?;
        rows.first().map(|row| read(&Row(row))).transpose()
    }

    pub fn one<T>(
        &self,
        query: &str,
        values: &[Value],
        read: impl FnOnce(&Row<'_>) -> Outcome<T>,
    ) -> Outcome<T> {
        let found = self.first(query, values, read)?;
        found.ok_or_else(|| other("a row was expected"))
    }

    pub fn exists(&self, query: &str, values: &[Value]) -> Outcome<bool> {
        Ok(!self.rows(query, values)?.is_empty())
    }

    /// How many rows it changes.
    pub fn execute(&self, query: &str, values: &[Value]) -> Outcome<u64> {
        let values: Vec<(&(dyn ToSql + Sync), Type)> = values
            .iter()
            .map(|value| (value as &(dyn ToSql + Sync), value.kind()))
            .collect();
        Ok(self.client.borrow_mut().execute_typed(query, &values)?)
    }

    pub fn batch(&self, statements: &str) -> Outcome<()> {
        Ok(self.client.borrow_mut().batch_execute(statements)?)
    }

    /// With the client, for what is copied whole.
    pub fn directly<T>(&self, work: impl FnOnce(&mut Client) -> Outcome<T>) -> Outcome<T> {
        work(&mut self.client.borrow_mut())
    }
}

pub struct Pool {
    config: Config,
    encrypted: bool,
    /// Where all the tables are.
    pub schema: String,
    idle: Mutex<Vec<Client>>,
}

impl Pool {
    pub fn new(address: &str, schema: &str) -> Outcome<Self> {
        // The error can have part of the address, which has the password.
        let mut config: Config = address
            .parse()
            .map_err(|_| other("the address of the database is not valid"))?;
        let here = config.get_hosts().iter().all(|host| match host {
            Host::Tcp(name) => {
                name == "localhost" || name.parse().is_ok_and(|ip: IpAddr| ip.is_loopback())
            }
            #[cfg(unix)]
            Host::Unix(_) => true,
        });
        let encrypted = !here;
        config.ssl_mode(if encrypted {
            SslMode::Require
        } else {
            SslMode::Disable
        });
        config.connect_timeout(Duration::from_secs(10));
        Ok(Self {
            config,
            encrypted,
            schema: schema.to_owned(),
            idle: Mutex::default(),
        })
    }

    fn connect(&self) -> Outcome<Client> {
        if !self.encrypted {
            return Ok(self.config.connect(NoTls)?);
        }
        let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(other)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(self.config.connect(MakeRustlsConnect::new(tls))?)
    }

    fn begin(&self, how: &str) -> Outcome<Db> {
        let begin = format!("{how}; SET LOCAL search_path TO {};", self.schema);
        // One that waited may have been closed from the other side.
        loop {
            let waiting = self
                .idle
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .pop();
            let Some(mut client) = waiting else { break };
            if client.batch_execute(&begin).is_ok() {
                return Ok(Db {
                    client: RefCell::new(client),
                });
            }
        }
        let mut client = self.connect()?;
        client.batch_execute(&begin)?;
        Ok(Db {
            client: RefCell::new(client),
        })
    }

    fn within<T>(&self, how: &str, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        let db = self.begin(how)?;
        let result = work(&db);
        let mut client = db.client.into_inner();
        let ended = client.batch_execute(if result.is_ok() { "COMMIT" } else { "ROLLBACK" });
        let healthy = ended.is_ok();
        let result = result.and_then(|value| ended.map(|()| value).map_err(Trouble::from));
        let mut idle = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        if healthy && idle.len() < IDLE {
            idle.push(client);
        }
        result
    }

    /// All that it reads is of the same moment.
    pub fn look<T>(&self, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        let how = format!("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY; {LIMITS}");
        self.within(&how, work)
    }

    /// All that it changes, or nothing. One at a time, so what is checked is still true when it
    /// is written.
    pub fn change<T>(&self, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        self.within(&format!("BEGIN; {LIMITS} {}", self.turn()), work)
    }

    /// The same without a limit of time, for whoever looks after the server.
    pub fn overhaul<T>(&self, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        self.within(&format!("BEGIN; {}", self.turn()), work)
    }

    fn turn(&self) -> String {
        format!("SELECT pg_advisory_xact_lock(hashtext('{}'))", self.schema)
    }

    #[cfg(test)]
    pub fn drop_all(&self) {
        let mut client = self.connect().unwrap();
        let query = "SELECT nspname FROM pg_namespace WHERE starts_with(nspname, $1)";
        for row in client.query(query, &[&self.schema]).unwrap() {
            let name: String = row.get(0);
            let drop = format!("DROP SCHEMA {name} CASCADE");
            client.batch_execute(&drop).unwrap();
        }
    }
}

impl From<postgres::Error> for Trouble {
    fn from(error: postgres::Error) -> Self {
        // A text with a zero inside, which PostgreSQL does not keep.
        if error.code() == Some(&SqlState::CHARACTER_NOT_IN_REPERTOIRE) {
            return Self::Refused(gummi_community::Refusal::BadRequest);
        }
        match error.as_db_error() {
            // Its detail has what was going to be kept.
            Some(inside) => Self::Other(format!("{}: {}", inside.code().code(), inside.message())),
            None => Self::Other(error.to_string()),
        }
    }
}
