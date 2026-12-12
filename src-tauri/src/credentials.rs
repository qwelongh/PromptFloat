use std::path::PathBuf;

#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
use windows_sys::Win32::Foundation::{GetLastError, LocalFree};
#[cfg(windows)]
use windows_sys::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};
#[cfg(windows)]
use windows_sys::Win32::Security::Cryptography::{
    CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
};

const TARGET: &str = "PromptFloat/api_key";

fn portable_dir() -> Option<PathBuf> {
    std::env::var_os("PROMPTFLOAT_PORTABLE_DIR").map(PathBuf::from)
}

fn portable_key_path() -> Option<PathBuf> {
    portable_dir().map(|dir| dir.join("api_key.bin"))
}

#[cfg(windows)]
fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let ok = CryptProtectData(
            &input,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        );
        if ok == 0 {
            return Err(format!(
                "DPAPI 加密失败（错误码 {}）",
                GetLastError()
            ));
        }
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData as *mut c_void);
        Ok(bytes)
    }
}

#[cfg(windows)]
fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        let ok = CryptUnprotectData(
            &input,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        );
        if ok == 0 {
            return Err(format!(
                "DPAPI 解密失败（错误码 {}）",
                GetLastError()
            ));
        }
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData as *mut c_void);
        Ok(bytes)
    }
}

#[cfg(not(windows))]
fn protect(_data: &[u8]) -> Result<Vec<u8>, String> {
    Err("DPAPI 仅在 Windows 上可用".to_string())
}

#[cfg(not(windows))]
fn unprotect(_data: &[u8]) -> Result<Vec<u8>, String> {
    Err("DPAPI 仅在 Windows 上可用".to_string())
}

pub fn save_api_key(value: &str) -> Result<(), String> {
    if let Some(path) = portable_key_path() {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("创建绿色版数据目录失败：{error}"))?;
        }
        let encrypted = protect(value.as_bytes())?;
        std::fs::write(&path, encrypted)
            .map_err(|error| format!("写入绿色版凭据失败：{error}"))?;
        return Ok(());
    }
    save_credential(value)
}

pub fn read_api_key() -> Option<String> {
    if let Some(path) = portable_key_path() {
        let encrypted = std::fs::read(path).ok()?;
        let bytes = unprotect(&encrypted).ok()?;
        return String::from_utf8(bytes).ok();
    }
    read_credential()
}

pub fn has_api_key() -> bool {
    read_api_key().map(|key| !key.is_empty()).unwrap_or(false)
}

pub fn delete_api_key() -> Result<(), String> {
    if let Some(path) = portable_key_path() {
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("删除绿色版凭据失败：{error}"))?;
        }
        return Ok(());
    }
    delete_credential()
}

#[cfg(windows)]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn save_credential(value: &str) -> Result<(), String> {
    let mut target = wide(TARGET);
    let mut user = wide("PromptFloat");
    let mut blob = value.as_bytes().to_vec();
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: user.as_mut_ptr(),
        ..Default::default()
    };
    let ok = unsafe { CredWriteW(&credential, 0) };
    if ok == 0 {
        Err(format!(
            "无法写入 Windows 凭据管理器（错误码 {}）",
            unsafe { GetLastError() }
        ))
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn save_credential(_value: &str) -> Result<(), String> {
    Err("Windows 凭据管理器仅在 Windows 上可用".to_string())
}

#[cfg(windows)]
fn read_credential() -> Option<String> {
    let target = wide(TARGET);
    let mut raw: *mut CREDENTIALW = std::ptr::null_mut();
    let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut raw) };
    if ok == 0 || raw.is_null() {
        return None;
    }
    let result = unsafe {
        let credential = &*raw;
        let bytes = std::slice::from_raw_parts(
            credential.CredentialBlob,
            credential.CredentialBlobSize as usize,
        );
        if bytes.len() >= 2
            && bytes.len() % 2 == 0
            && bytes.chunks_exact(2).all(|pair| pair[1] == 0)
        {
            let utf16: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                .collect();
            String::from_utf16(&utf16).ok()
        } else {
            String::from_utf8(bytes.to_vec()).ok()
        }
    };
    unsafe { CredFree(raw as *const c_void) };
    result
}

#[cfg(not(windows))]
fn read_credential() -> Option<String> {
    None
}

#[cfg(windows)]
fn delete_credential() -> Result<(), String> {
    let target = wide(TARGET);
    let ok = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
    if ok == 0 {
        let code = unsafe { GetLastError() };
        if code == 1168 {
            Ok(())
        } else {
            Err(format!("无法删除 Windows 凭据（错误码 {code}）"))
        }
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn delete_credential() -> Result<(), String> {
    Ok(())
}