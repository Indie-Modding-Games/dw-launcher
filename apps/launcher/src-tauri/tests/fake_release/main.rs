use base64::Engine;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Cursor, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use dwe_launcher::failure::code;
use dwe_launcher::manifest::platform_key;
use dwe_launcher::releases::{Client, UpdateChannel};
use dwe_launcher::store::GameStore;
use dwe_launcher::{updates, verify};

const KEY: &str = "placeholder-beta-key-for-tests-0123456789";
const REPO: &str = "team/game";
const TESTING: UpdateChannel = UpdateChannel::Testing;
const STABLE: UpdateChannel = UpdateChannel::Stable;

mod server;
mod release;
mod private_server;
mod beta_gateway;
mod channels;
mod extras;

use release::*;
use server::*;

