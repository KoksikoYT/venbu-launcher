//! Opt-in local Discord IPC. No account data, server addresses or credentials.
pub fn valid_id(id:&str)->bool{(17..=20).contains(&id.len())&&id.bytes().all(|b|b.is_ascii_digit())&&id.parse::<u64>().is_ok_and(|n|n>0)}
#[derive(Default)]
pub struct Controller{desired:Option<String>,tx:Option<std::sync::mpsc::Sender<Option<String>>>}
impl Controller{
 pub fn sync(&mut self,enabled:bool,id:&str){
  let next=if enabled&&valid_id(id){Some(id.to_owned())}else{None};
  if self.desired==next{return}self.desired=next.clone();
  if self.tx.is_none()&&next.is_none(){return}
  if self.tx.is_none(){let(tx,rx)=std::sync::mpsc::channel();self.tx=Some(tx);std::thread::spawn(move||platform::run(rx));}
  if self.tx.as_ref().is_some_and(|tx|tx.send(next).is_err()){self.tx=None;self.desired=None;}
 }
}
#[cfg(windows)]
mod platform{
 use std::{fs::{File,OpenOptions},io::{self,Read,Write},os::windows::io::AsRawHandle,sync::mpsc::{Receiver,RecvTimeoutError},time::{Duration,Instant}};
 use serde_json::{json,Value};
 const MAX:u32=65536;
 fn invalid()->io::Error{io::ErrorKind::InvalidData.into()}
 fn write_frame(pipe:&mut File,op:u32,value:&Value)->io::Result<()>{
  let bytes=serde_json::to_vec(value)?;if bytes.len()>MAX as usize{return Err(invalid())}
  let mut frame=Vec::with_capacity(bytes.len()+8);frame.extend(op.to_le_bytes());frame.extend((bytes.len() as u32).to_le_bytes());frame.extend(bytes);pipe.write_all(&frame)
 }
 fn available(pipe:&File,n:u32,deadline:Instant)->io::Result<()>{
  use std::ffi::c_void;
  #[link(name="kernel32")]extern "system"{fn PeekNamedPipe(pipe:*mut c_void,buffer:*mut c_void,size:u32,read:*mut u32,available:*mut u32,left:*mut u32)->i32;}
  loop{let mut count=0;if unsafe{PeekNamedPipe(pipe.as_raw_handle(),std::ptr::null_mut(),0,std::ptr::null_mut(),&mut count,std::ptr::null_mut())}==0{return Err(io::Error::last_os_error())}if count>=n{return Ok(())}if Instant::now()>=deadline{return Err(io::ErrorKind::TimedOut.into())}std::thread::sleep(Duration::from_millis(25));}
 }
 fn receive(pipe:&mut File)->io::Result<(u32,Value)>{
  let deadline=Instant::now()+Duration::from_secs(2);available(pipe,8,deadline)?;let mut header=[0u8;8];pipe.read_exact(&mut header)?;
  let op=u32::from_le_bytes(header[..4].try_into().unwrap());let size=u32::from_le_bytes(header[4..].try_into().unwrap());if size>MAX{return Err(invalid())}
  available(pipe,size,deadline)?;let mut body=vec![0;size as usize];pipe.read_exact(&mut body)?;Ok((op,serde_json::from_slice(&body)?))
 }
 fn connect(id:&str)->io::Result<File>{
  for n in 0..10{
   if let Ok(mut pipe)=OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")){
    write_frame(&mut pipe,0,&json!({"v":1,"client_id":id}))?;
    let(op,msg)=receive(&mut pipe)?;if op!=1||msg["evt"]!="READY"{return Err(invalid())}
    return Ok(pipe)
   }
  }Err(io::ErrorKind::NotFound.into())
 }
 fn set_activity(pipe:&mut File,active:bool)->io::Result<()>{
  let activity=if active{json!({"details":"Venbu Launcher","state":"Minecraft Java Edition","instance":false})}else{Value::Null};
  write_frame(pipe,1,&json!({"cmd":"SET_ACTIVITY","args":{"pid":std::process::id(),"activity":activity},"nonce":format!("venbu-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos())}))?;
  let(op,msg)=receive(pipe)?;if op!=1||msg["evt"]=="ERROR"{return Err(invalid())}Ok(())
 }
 pub fn run(rx:Receiver<Option<String>>){
  let mut desired:Option<String>=None;let mut pipe:Option<File>=None;
  loop{
   // Disabled RPC has no periodic wakeups; wait indefinitely until a new setting arrives.
   let event=if desired.is_none(){rx.recv().map_err(|_|RecvTimeoutError::Disconnected)}else{rx.recv_timeout(Duration::from_secs(10))};
   match event{
    Ok(next)=>{if desired!=next{if let Some(mut old)=pipe.take(){let _=set_activity(&mut old,false);}desired=next;}},
    Err(RecvTimeoutError::Disconnected)=>{if let Some(mut old)=pipe.take(){let _=set_activity(&mut old,false);}return},
    Err(RecvTimeoutError::Timeout)=>{}
   }
   if let Some(id)=&desired{if pipe.is_none(){if let Ok(mut p)=connect(id){if set_activity(&mut p,true).is_ok(){pipe=Some(p)}}}else if let Some(p)=&mut pipe{if set_activity(p,true).is_err(){pipe=None;}}}
  }
 }
}
#[cfg(not(windows))]
mod platform{pub fn run(rx:std::sync::mpsc::Receiver<Option<String>>){while rx.recv().is_ok(){}}}
#[cfg(test)]mod tests{use super::*;#[test]fn ids(){assert!(valid_id("123456789012345678"));for id in ["","abcd","000000000000000000","18446744073709551616","123/56789012345678"]{assert!(!valid_id(id));}}}
