//! The reference sync server (`synckhub_core`) over its HTTP routes.

mod capabilities;
mod clients;
mod common;
mod copies;
mod crash_points;
mod end_to_end;
mod history_and_leases;
mod remote_reads;
mod server_checkout;
mod state_reads;
mod write_path;
