//! Ophelia's Safe Sanatorium: a hospital platform beside an unchanged kernoid, which keeps the staff and their logins.

pub mod access;
pub mod computers;
pub mod config;
pub mod emergency_copy;
pub mod house;
pub mod leavers;
pub mod pages;
pub mod parts;
pub mod patients;
pub mod roles;
pub mod staff_computer;
pub mod tiny_ward;
pub mod wards;
pub mod web;

/// The database's tables, made by its owner (`sanatorium migrate`).
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!();
