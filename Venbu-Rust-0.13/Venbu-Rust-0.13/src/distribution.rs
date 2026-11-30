pub fn store_managed()->bool{
 #[cfg(windows)]{
  #[link(name="kernel32")]
  extern "system" {fn GetCurrentPackageFullName(length:*mut u32,name:*mut u16)->i32;}
  let mut length=0u32;
  // ERROR_INSUFFICIENT_BUFFER means this process has package identity.
  let code=unsafe{GetCurrentPackageFullName(&mut length,std::ptr::null_mut())};
  code==122||code==0
 }
 #[cfg(not(windows))]{false}
}
