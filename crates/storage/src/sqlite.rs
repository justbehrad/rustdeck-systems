//! Small, private Windows SQLite boundary. SQL is static, values are bound separately.
//! No application-controlled extensions, callbacks, or multi-statement input.
use std::{
    ffi::{CString, c_void},
    path::Path,
    ptr,
};

type Handle = *mut c_void;
const OK: i32 = 0;
const ROW: i32 = 100;
const DONE: i32 = 101;
const READ_WRITE: i32 = 2;
const CREATE: i32 = 4;
const FULL_MUTEX: i32 = 0x10000;

#[link(name = "winsqlite3", kind = "raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(name: *const u8, db: *mut Handle, flags: i32, vfs: *const u8) -> i32;
    fn sqlite3_close(db: Handle) -> i32;
    fn sqlite3_prepare_v2(
        db: Handle,
        sql: *const u8,
        len: i32,
        stmt: *mut Handle,
        tail: *mut *const u8,
    ) -> i32;
    fn sqlite3_bind_text(
        stmt: Handle,
        n: i32,
        text: *const u8,
        len: i32,
        drop_fn: Option<unsafe extern "C" fn(Handle)>,
    ) -> i32;
    fn sqlite3_step(stmt: Handle) -> i32;
    fn sqlite3_column_text(stmt: Handle, n: i32) -> *const u8;
    fn sqlite3_column_bytes(stmt: Handle, n: i32) -> i32;
    fn sqlite3_finalize(stmt: Handle) -> i32;
    fn sqlite3_busy_timeout(db: Handle, millis: i32) -> i32;
}

pub(super) struct Db(Handle);
// SAFETY: Connections are opened with FULL_MUTEX. They may move between workers,
// but no borrowed column pointer or prepared statement escapes a call. Db is !Sync.
unsafe impl Send for Db {}

struct Statement(Handle);
impl Drop for Statement {
    fn drop(&mut self) {
        // SAFETY: Unique owner of the prepared statement. Db outlives every statement.
        unsafe {
            sqlite3_finalize(self.0);
        }
    }
}
impl Drop for Db {
    fn drop(&mut self) {
        // SAFETY: Non-null unique owner, including a failed open returning a connection.
        unsafe {
            sqlite3_close(self.0);
        }
    }
}

fn db_error(code: i32) -> String {
    match code {
        5 | 6 => "4: Local database is busy. Close other writers and try again.".into(),
        8 | 13 | 14 => "3: Cannot save the local journal. Check disk space and permissions.".into(),
        _ => format!(
            "SQLite error {code}. Close the app, back up the data folder and restore a known-good copy."
        ),
    }
}

impl Db {
    pub fn open(path: &Path) -> Result<Self, String> {
        let name = CString::new(path.to_str().ok_or("Invalid database path.")?)
            .map_err(|_| "Invalid database path.")?;
        let mut ptr_db = ptr::null_mut();
        // SAFETY: The NUL-terminated UTF-8 name and out-parameter live through open.
        let code = unsafe {
            sqlite3_open_v2(
                name.as_ptr().cast(),
                &mut ptr_db,
                READ_WRITE | CREATE | FULL_MUTEX,
                ptr::null(),
            )
        };
        if ptr_db.is_null() {
            return Err(db_error(code));
        }
        let db = Self(ptr_db);
        if code != OK {
            return Err(db_error(code));
        }
        // SAFETY: Connection was successfully opened above.
        let code = unsafe { sqlite3_busy_timeout(db.0, 600) };
        if code != OK {
            return Err(db_error(code));
        }
        Ok(db)
    }

    pub fn execute(&self, sql: &'static str, params: &[&str]) -> Result<(), String> {
        self.query(sql, params).map(drop)
    }

    /// The caller asks for a single non-null column (one string per result row).
    pub fn query(&self, sql: &'static str, params: &[&str]) -> Result<Vec<String>, String> {
        let mut handle = ptr::null_mut();
        // SAFETY: The explicitly sized statement is static. A null tail ignores trailing SQL.
        let code = unsafe {
            sqlite3_prepare_v2(
                self.0,
                sql.as_ptr(),
                sql.len().try_into().map_err(|_| "SQL too long")?,
                &mut handle,
                ptr::null_mut(),
            )
        };
        if code != OK || handle.is_null() {
            return Err(db_error(code));
        }
        let stmt = Statement(handle);
        for (i, p) in params.iter().enumerate() {
            let len = p.len().try_into().map_err(|_| "Setting data too large.")?;
            // SAFETY: SQLITE_STATIC (None) borrows UTF-8 bytes from params.
            // Params are valid for this entire call and stmt is finalized before return.
            let code = unsafe { sqlite3_bind_text(stmt.0, i as i32 + 1, p.as_ptr(), len, None) };
            if code != OK {
                return Err(db_error(code));
            }
        }
        let mut rows = Vec::new();
        loop {
            // SAFETY: All parameters bound on a valid statement. The row remains valid
            // until the next step. Copy the first column before stepping or finalizing.
            unsafe {
                match sqlite3_step(stmt.0) {
                    ROW => {
                        let data = sqlite3_column_text(stmt.0, 0);
                        let len = sqlite3_column_bytes(stmt.0, 0);
                        if data.is_null() || len < 0 {
                            return Err("Missing local database field.".into());
                        }
                        let bytes = std::slice::from_raw_parts(data, len as usize);
                        rows.push(
                            std::str::from_utf8(bytes)
                                .map_err(|_| "Invalid local database text.")?
                                .to_owned(),
                        );
                    }
                    DONE => return Ok(rows),
                    code => return Err(db_error(code)),
                }
            }
        }
    }

    pub fn transaction<T>(&self, action: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        self.transaction_with("BEGIN IMMEDIATE", action)
    }

    pub fn snapshot<T>(&self, action: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        self.transaction_with("BEGIN", action)
    }

    fn transaction_with<T>(
        &self,
        begin: &'static str,
        action: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        self.execute(begin, &[])?;
        let result = action().and_then(|v| {
            self.execute("COMMIT", &[])?;
            Ok(v)
        });
        if result.is_err() {
            let _ = self.execute("ROLLBACK", &[]);
        }
        result
    }
}
