use std::{io::{Read,Write},net::{TcpStream,ToSocketAddrs},time::{Duration,Instant}};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Server{pub name:String,pub address:String,pub favorite:bool}
pub fn parse_address(raw:&str)->Result<(String,u16),String>{
 let raw=raw.trim();if raw.is_empty()||raw.len()>253||raw.chars().any(|c|c.is_whitespace()||c.is_control())||raw.contains(['/', '\\','@','#','?']){return Err("Nieprawidłowy adres serwera".into())}
 let(host,port)=if let Some((h,p))=raw.rsplit_once(':'){(h,p.parse::<u16>().map_err(|_|"Nieprawidłowy port")?)}else{(raw,25565)};
 if host.is_empty()||!host.as_bytes()[0].is_ascii_alphanumeric()||port==0||!host.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-')){return Err("Wprowadź domenę lub IPv4, opcjonalnie :port".into())}
 Ok((host.to_owned(),port))
}
pub fn supports_quickplay(mc:&str)->bool{
 let v=mc.split('.').map(str::parse::<u32>).collect::<Result<Vec<_>,_>>();
 matches!(v,Ok(v) if (v.len()==2||v.len()==3)&&v[0]==1&&v[1]>=20)
}
fn varint(mut v:u32,out:&mut Vec<u8>){loop{let b=(v&127)as u8;v>>=7;out.push(if v==0{b}else{b|128});if v==0{break}}}
fn read_varint(r:&mut impl Read)->std::io::Result<u32>{let mut n=0;for shift in (0..35).step_by(7){let mut b=[0];r.read_exact(&mut b)?;if shift==28&&b[0]&0xf0!=0{return Err(std::io::ErrorKind::InvalidData.into())}n|=((b[0]&127)as u32)<<shift;if b[0]&128==0{return Ok(n)}}Err(std::io::ErrorKind::InvalidData.into())}
fn packet(stream:&mut TcpStream,p:&[u8])->std::io::Result<()>{let mut b=Vec::new();varint(p.len()as u32,&mut b);b.extend(p);stream.write_all(&b)}
pub fn ping(address:&str)->Result<String,String>{
 let(host,port)=parse_address(address)?;
 let mut stream=None;
 for a in (host.as_str(),port).to_socket_addrs().map_err(|e|e.to_string())?.take(4){
  if let Ok(s)=TcpStream::connect_timeout(&a,Duration::from_secs(2)){stream=Some(s);break}
 }
 let mut stream=stream.ok_or("Brak połączenia TCP (adres bez rozwiązywania rekordów SRV)")?;
 stream.set_read_timeout(Some(Duration::from_secs(3))).map_err(|e|e.to_string())?;
 stream.set_write_timeout(Some(Duration::from_secs(3))).map_err(|e|e.to_string())?;
 let mut handshake=vec![0];varint(u32::MAX,&mut handshake);varint(host.len()as u32,&mut handshake);handshake.extend(host.as_bytes());handshake.extend(port.to_be_bytes());handshake.push(1);
 packet(&mut stream,&handshake).map_err(|e|e.to_string())?;packet(&mut stream,&[0]).map_err(|e|e.to_string())?;
 let length=read_varint(&mut stream).map_err(|e|e.to_string())? as usize;if length==0||length>65536{return Err("Nieprawidłowa odpowiedź statusu".into())}
 let mut bytes=vec![0;length];stream.read_exact(&mut bytes).map_err(|e|e.to_string())?;let mut r=bytes.as_slice();
 if read_varint(&mut r).map_err(|e|e.to_string())?!=0{return Err("Nieprawidłowy pakiet statusu".into())}
 let n=read_varint(&mut r).map_err(|e|e.to_string())? as usize;if n!=r.len(){return Err("Nieprawidłowa długość statusu".into())}
 let v:serde_json::Value=serde_json::from_slice(r).map_err(|e|e.to_string())?;
 let start=Instant::now();let p=[1,0,0,0,0,0,0,0,1];packet(&mut stream,&p).map_err(|e|e.to_string())?;
 if read_varint(&mut stream).map_err(|e|e.to_string())?!=9{return Err("Nieprawidłowa odpowiedź ping".into())}
 let mut echo=[0;9];stream.read_exact(&mut echo).map_err(|e|e.to_string())?;if echo!=p{return Err("Nieprawidłowy pong".into())}
 Ok(format!("{} ms · gracze {}/{}",start.elapsed().as_millis(),v["players"]["online"].as_u64().map(|n|n.to_string()).unwrap_or("—".into()),v["players"]["max"].as_u64().map(|n|n.to_string()).unwrap_or("—".into())))
}
#[cfg(test)]mod tests{use super::*;#[test]fn validate(){assert_eq!(parse_address("example.org:25566").unwrap(),("example.org".into(),25566));for a in ["https://example.org","host:0","a b","--x:bad"]{assert!(parse_address(a).is_err());}assert!(supports_quickplay("1.21.4"));assert!(!supports_quickplay("1.19.4"));assert!(!supports_quickplay("snapshot"));}}
