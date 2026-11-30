// Prevent two launcher processes racing on shared settings/runtime files.
#[cfg(windows)]
mod platform{
 use std::ffi::c_void;
 #[link(name="kernel32")]
 extern "system"{
  fn CreateMutexW(attributes:*mut c_void,initial_owner:i32,name:*const u16)->*mut c_void;
  fn WaitForSingleObject(handle:*mut c_void,millis:u32)->u32;
  fn ReleaseMutex(handle:*mut c_void)->i32;
  fn CloseHandle(handle:*mut c_void)->i32;
 }
 #[link(name="user32")]
 extern "system"{fn MessageBoxW(hwnd:*mut c_void,text:*const u16,caption:*const u16,kind:u32)->i32;}
 pub struct Guard(*mut c_void);
 impl Drop for Guard{fn drop(&mut self){unsafe{ReleaseMutex(self.0);CloseHandle(self.0);}}}
 fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
 pub fn acquire()->Option<Guard>{
  let name=wide("Local\\VenbuLauncher-SharedState-v1");
  let handle=unsafe{CreateMutexW(std::ptr::null_mut(),0,name.as_ptr())};
  if !handle.is_null(){let status=unsafe{WaitForSingleObject(handle,4000)};
   if status==0||status==0x80{return Some(Guard(handle))}
   unsafe{CloseHandle(handle);}
  }
  let msg=wide("Venbu jest już uruchomiony lub nie udało się uzyskać blokady. Zamknij poprzednią instancję.");let title=wide("Venbu Launcher");
  unsafe{MessageBoxW(std::ptr::null_mut(),msg.as_ptr(),title.as_ptr(),0x40);}
  None
 }
}
#[cfg(windows)]pub use platform::acquire;
#[cfg(not(windows))]pub fn acquire()->Option<()>{Some(())}
