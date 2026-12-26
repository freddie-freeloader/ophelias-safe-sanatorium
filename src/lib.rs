//! Ophelia's Safe Sanatorium: a hospital platform beside an unchanged kernoid, which keeps the staff and their logins.

pub mod access;
pub mod config;
pub mod house;
pub mod pages;
pub mod parts;
pub mod patients;
pub mod roles;
pub mod tiny_ward;
pub mod wards;
pub mod web;

/// The database's tables, made by its owner (`sanatorium migrate`).
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();
