//! Optional, incremental diagnostics outside the versioned report and application streams.

use serde_json::{Value, json};
use std::fs::{File, OpenOptions, Permissions};
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub(super) struct TraceFile(Arc<Mutex<Option<File>>>);

impl TraceFile {
    pub fn create(
        path: Option<&Path>,
        report: Option<&Path>,
        output: Option<&Path>,
    ) -> Result<Option<Self>, String> {
        let Some(path) = path else { return Ok(None) };
        let cwd = std::env::current_dir().map_err(|error| error.to_string())?;
        let protected: Vec<_> = report
            .into_iter()
            .chain(output)
            .map(|p| cwd.join(p))
            .collect();
        let file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)
            .map_err(|error| format!("cannot create new trace file: {error}"))?;
        // Case aliases of two new destinations can only be resolved after one exists.
        let check = super::report::conflicts(&cwd.join(path), &protected).and_then(|conflict| {
            if conflict {
                return Err("trace conflicts with execution report or output".into());
            }
            file.set_permissions(Permissions::from_mode(0o600))
                .map_err(|_| "cannot protect trace file".into())
        });
        if let Err(error) = check {
            let _ = std::fs::remove_file(path);
            return Err(error);
        }
        Ok(Some(Self(Arc::new(Mutex::new(Some(file))))))
    }

    fn write(&self, record: &Value) {
        let mut bytes = record.to_string().into_bytes();
        bytes.push(b'\n');
        // A partial line must stay last. Report the failure after normal session cleanup.
        if let Ok(mut writer) = self.0.lock()
            && let Some(file) = writer.as_mut()
            && file.write_all(&bytes).is_err()
        {
            *writer = None;
        }
    }

    pub fn error(&self) -> Option<&'static str> {
        (!self.0.lock().is_ok_and(|writer| writer.is_some()))
            .then_some("cannot write invocation trace")
    }
}

pub(super) struct Trace {
    file: TraceFile,
    document: Option<String>,
    index: Option<usize>,
    pub session_id: String,
}

impl Trace {
    pub fn new(file: &TraceFile, document: Option<&Path>, index: Option<usize>) -> Self {
        Self {
            file: file.clone(),
            document: document.map(|path| path.to_string_lossy().into_owned()),
            index,
            session_id: uuid::Uuid::new_v4().to_string(),
        }
    }

    fn base(&self) -> Value {
        json!({"session_id":self.session_id,"document":self.document,"document_index":self.index})
    }

    pub fn worker(&self, event: &str, launch: Instant) {
        let mut record = self.base();
        record["event"] = json!(event);
        record["elapsed_ms"] = json!(launch.elapsed().as_millis());
        self.file.write(&record);
    }

    pub fn admit(&self, ordinal: usize, id: &str) -> Call {
        let mut record = self.base();
        record["ordinal"] = json!(ordinal);
        record["request_id"] = json!(id);
        let mut call = Call {
            file: self.file.clone(),
            record,
            started: Instant::now(),
        };
        call.phase("admitted");
        call
    }
}

pub(super) struct Call {
    file: TraceFile,
    record: Value,
    started: Instant,
}

impl Call {
    pub fn route(&mut self, cold_reason: Option<&str>, rejected: bool) {
        self.record["route"] = json!(if cold_reason.is_some() {
            "cold"
        } else {
            "warm"
        });
        if let Some(reason) = cold_reason {
            // Adapters supply refusal codes. Never copy free-form messages into the trace.
            let code = if (1..=64).contains(&reason.len())
                && reason
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            {
                reason
            } else {
                "adapter_refusal"
            };
            self.record["cold_reason"] = json!(code);
        }
        self.phase(if rejected { "rejected" } else { "routed" });
    }

    pub fn interruption(&mut self, cause: &'static str, detail: &'static str) {
        self.record["cause"] = json!(cause);
        self.record["detail"] = json!(detail);
    }

    pub fn phase(&mut self, event: &str) {
        self.record["event"] = json!(event);
        self.record["elapsed_ms"] = json!(self.started.elapsed().as_millis());
        self.file.write(&self.record);
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        if self.record["event"] != "released" {
            self.record["last_phase"] = self.record["event"].take();
            self.phase("interrupted");
        }
    }
}
