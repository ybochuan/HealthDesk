// Native P4 credential storage; read is sealed to the validated, exact probe or member-analysis recipient.
use super::credentials::{ReadPermit, SecretsProvider, SendSecretsProvider};
use crate::{error_codes as ec, Result};

#[derive(Default)]
pub(crate) struct WindowsCredentials;

const MAX_BLOB_BYTES: usize = 2560; // Windows CRED_MAX_CREDENTIAL_BLOB_SIZE.
#[cfg(not(test))]
const PREFIX: &str = "HealthDesk:P4:v1:";
#[cfg(test)]
const PREFIX: &str = "HealthDesk:P4:synthetic-test:v1:";

fn target(handle: &str) -> Result<Vec<u16>> {
    if handle.len() != 32
        || !handle
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(ec::INPUT_INVALID);
    }
    Ok(PREFIX
        .encode_utf16()
        .chain(handle.encode_utf16())
        .chain(Some(0))
        .collect())
}

fn check_blob(secret: &[u8]) -> Result<()> {
    if (1..=MAX_BLOB_BYTES).contains(&secret.len()) {
        Ok(())
    } else {
        Err(ec::INPUT_INVALID)
    }
}

impl SecretsProvider for WindowsCredentials {
    fn write(&mut self, handle: &str, secret: &[u8]) -> Result<()> {
        let mut target = target(handle)?;
        check_blob(secret)?;
        platform::write(&mut target, secret)
    }
    fn delete(&mut self, handle: &str) -> Result<()> {
        platform::delete(&target(handle)?)
    }
    fn contains(&mut self, handle: &str) -> Result<bool> {
        platform::contains(&target(handle)?)
    }
}

impl SendSecretsProvider for WindowsCredentials {
    fn read_authorized(&mut self, permit: &ReadPermit<'_>) -> Result<zeroize::Zeroizing<Vec<u8>>> {
        platform::read_authorized(&target(permit.handle())?)
    }
}

#[cfg(not(windows))]
mod platform {
    use super::*;
    pub(super) fn read_authorized(_: &[u16]) -> Result<zeroize::Zeroizing<Vec<u8>>> {
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub(super) fn write(_: &mut [u16], _: &[u8]) -> Result<()> {
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub(super) fn delete(_: &[u16]) -> Result<()> {
        Err(ec::INTERNAL_UNAVAILABLE)
    }
    pub(super) fn contains(_: &[u16]) -> Result<bool> {
        Err(ec::INTERNAL_UNAVAILABLE)
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        ptr::{null_mut, NonNull},
        sync::Mutex,
    };
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_NOT_FOUND},
        Security::Credentials::{
            CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
            CRED_TYPE_GENERIC,
        },
    };
    use zeroize::{Zeroize, Zeroizing};

    // CredWriteW is an upsert: serialize our same-process check/write operations.
    // Cross-process publication relies on native random single-use handles and the DB CAS.
    static MUTATION: Mutex<()> = Mutex::new(());

    // WinCred returns one allocation for the whole record. No borrow escapes this owner.
    struct OwnedRecord(NonNull<CREDENTIALW>);
    impl Drop for OwnedRecord {
        fn drop(&mut self) {
            // SAFETY: acquired on successful CredReadW only, with exclusive ownership.
            // Windows owns the layout (blob pointer/length) and requires CredFree.
            unsafe {
                let r = self.0.as_ref();
                if !r.CredentialBlob.is_null() && r.CredentialBlobSize != 0 {
                    std::slice::from_raw_parts_mut(r.CredentialBlob, r.CredentialBlobSize as usize)
                        .zeroize();
                }
                CredFree(self.0.as_ptr().cast());
            }
        }
    }

    fn read(target: &[u16]) -> Result<Option<OwnedRecord>> {
        let mut out = null_mut();
        // SAFETY: target() exclusively creates NUL-terminated names; out is writable.
        if unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut out) } == 0 {
            let error = unsafe { GetLastError() };
            return if error == ERROR_NOT_FOUND {
                Ok(None)
            } else {
                #[cfg(test)]
                eprintln!("CI WinCred read failed: OS status {error}");
                Err(ec::STORAGE_FAILED)
            };
        }
        NonNull::new(out)
            .map(|p| Some(OwnedRecord(p)))
            .ok_or(ec::STORAGE_FAILED)
    }

    pub(super) fn read_authorized(target: &[u16]) -> Result<Zeroizing<Vec<u8>>> {
        let record = read(target)?.ok_or(ec::STORAGE_FAILED)?;
        // SAFETY: the pointer and size refer to the CredReadW-owned record, valid until Drop.
        // Reject missing/oversized blobs before allocating. Both the OS buffer and this one
        // wipe independently on every return path.
        let r = unsafe { record.0.as_ref() };
        let n = r.CredentialBlobSize as usize;
        if r.Type != CRED_TYPE_GENERIC
            || r.CredentialBlob.is_null()
            || !(1..=MAX_BLOB_BYTES).contains(&n)
        {
            return Err(ec::STORAGE_FAILED);
        }
        Ok(Zeroizing::new(
            unsafe { std::slice::from_raw_parts(r.CredentialBlob, n) }.to_vec(),
        ))
    }

    pub(super) fn contains(target: &[u16]) -> Result<bool> {
        Ok(read(target)?.is_some())
    }

    pub(super) fn write(target: &mut [u16], secret: &[u8]) -> Result<()> {
        let _guard = MUTATION.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        if contains(target)? {
            return Err(ec::OPERATION_CONFLICT);
        }
        // The OS signature uses mutable pointers even for its input blob. Never cast
        // the caller's borrowed bytes to mutable; our one bounded copy wipes on drop.
        let mut blob = Zeroizing::new(secret.to_vec());
        // SAFETY: the remaining optional pointers/flags/timestamps are null/zero.
        let mut credential: CREDENTIALW = unsafe { std::mem::zeroed() };
        credential.Type = CRED_TYPE_GENERIC;
        credential.TargetName = target.as_mut_ptr();
        credential.CredentialBlobSize = blob.len() as u32;
        credential.CredentialBlob = blob.as_mut_ptr();
        // Persistent on this machine for this Windows user, not Windows-wide or roaming.
        credential.Persist = CRED_PERSIST_LOCAL_MACHINE;
        // SAFETY: all pointers remain valid throughout the synchronous call.
        if unsafe { CredWriteW(&credential, 0) } == 0 {
            #[cfg(test)]
            eprintln!("CI WinCred write failed: OS status {}", unsafe {
                GetLastError()
            });
            Err(ec::STORAGE_FAILED)
        } else {
            Ok(())
        }
    }

    pub(super) fn delete(target: &[u16]) -> Result<()> {
        let _guard = MUTATION.lock().map_err(|_| ec::INTERNAL_UNAVAILABLE)?;
        // SAFETY: NUL-terminated namespace-constrained target, exact type, no enumeration.
        if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0
            && unsafe { GetLastError() } != ERROR_NOT_FOUND
        {
            Err(ec::STORAGE_FAILED)
        } else {
            Ok(())
        }
    }

    #[cfg(test)]
    pub(super) fn matches_test_blob(target: &[u16], expected: &[u8]) -> Result<bool> {
        let Some(record) = read(target)? else {
            return Ok(false);
        };
        // SAFETY: held OS allocation with API-provided pointer/length, not returned to caller.
        let r = unsafe { record.0.as_ref() };
        Ok(r.CredentialBlobSize as usize == expected.len()
            && !r.CredentialBlob.is_null()
            && unsafe { std::slice::from_raw_parts(r.CredentialBlob, expected.len()) } == expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_use_only_canonical_native_handles() {
        let id = "0123456789abcdef0123456789abcdef";
        assert!(target(id).is_ok());
        for bad in [
            "",
            "0123456789abcdef",
            "0123456789abcdef0123456789abcdeF",
            "0123456789abcdef0123456789abcde/",
            "0123456789abcdef0123456789abcde\0",
            "HealthDesk:P4:v1:0123456789abcdef",
        ] {
            let mut store = WindowsCredentials;
            assert_eq!(store.contains(bad), Err(ec::INPUT_INVALID));
            assert_eq!(store.write(bad, &[1]), Err(ec::INPUT_INVALID));
            assert_eq!(store.delete(bad), Err(ec::INPUT_INVALID));
        }
    }

    #[test]
    fn blob_bounds_are_checked_before_platform_calls() {
        let id = "00000000000000000000000000000000";
        assert_eq!(WindowsCredentials.write(id, &[]), Err(ec::INPUT_INVALID));
        assert_eq!(
            WindowsCredentials.write(id, &[0; 2561]),
            Err(ec::INPUT_INVALID)
        );
        assert!(check_blob(&[0; 2560]).is_ok());
    }

    #[cfg(not(windows))]
    #[test]
    fn unsupported_platform_has_no_store_or_plaintext_fallback() {
        let id = "00112233445566778899aabbccddeeff";
        let mut store = WindowsCredentials;
        assert_eq!(store.write(id, &[7]), Err(ec::INTERNAL_UNAVAILABLE));
        assert_eq!(store.contains(id), Err(ec::INTERNAL_UNAVAILABLE));
        assert_eq!(store.delete(id), Err(ec::INTERNAL_UNAVAILABLE));
    }

    #[cfg(windows)]
    #[test]
    fn windows_synthetic_write_collision_and_idempotent_delete() {
        use std::fmt::Write;
        use zeroize::Zeroizing;
        let mut id = String::with_capacity(32);
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).unwrap();
        for x in nonce {
            write!(id, "{x:02x}").unwrap();
        }
        let mut key = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *key).unwrap();

        // Never enumerate the vault or touch a pre-existing target. The cfg(test)
        // target namespace is separate even if an improbable handle collision occurs.
        let mut store = WindowsCredentials;
        assert!(!store.contains(&id).unwrap());
        store.write(&id, &key[..]).unwrap();
        struct Cleanup<'a>(&'a str);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                let _ = WindowsCredentials.delete(self.0);
            }
        }
        let _cleanup = Cleanup(&id);
        assert!(store.contains(&id).unwrap());
        assert_eq!(store.write(&id, &[0; 4]), Err(ec::OPERATION_CONFLICT));
        assert!(platform::matches_test_blob(&target(&id).unwrap(), &key[..]).unwrap());
        assert!(
            platform::read_authorized(&target(&id).unwrap())
                .unwrap()
                .as_slice()
                == &key[..]
        );
        store.delete(&id).unwrap();
        assert!(!store.contains(&id).unwrap());
        assert!(matches!(
            platform::read_authorized(&target(&id).unwrap()),
            Err(ec::STORAGE_FAILED)
        ));
        store.delete(&id).unwrap();
    }
}
