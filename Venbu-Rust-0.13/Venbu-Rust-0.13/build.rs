#[path="src/branding.rs"] mod branding;
fn u16le(v:&mut Vec<u8>,n:u16){v.extend_from_slice(&n.to_le_bytes());}
fn u32le(v:&mut Vec<u8>,n:u32){v.extend_from_slice(&n.to_le_bytes());}
fn dib(size:usize)->Vec<u8>{
 let rgba=branding::rgba(size);let stride=((size+31)/32)*4;
 let mut out=Vec::new();u32le(&mut out,40);u32le(&mut out,size as u32);u32le(&mut out,(size*2) as u32);u16le(&mut out,1);u16le(&mut out,32);u32le(&mut out,0);u32le(&mut out,(size*size*4+stride*size) as u32);for _ in 0..4{u32le(&mut out,0);}
 for y in (0..size).rev(){for x in 0..size{let i=(y*size+x)*4;out.extend_from_slice(&[rgba[i+2],rgba[i+1],rgba[i],rgba[i+3]]);}}
 for y in (0..size).rev(){let mut row=vec![0u8;stride];for x in 0..size{if rgba[(y*size+x)*4+3]==0{row[x/8]|=0x80>>(x%8);}}out.extend_from_slice(&row);}
 out
}
fn icon()->Vec<u8>{
 let sizes=[16usize,24,32,48,64,128,256];let images=sizes.iter().map(|&s|dib(s)).collect::<Vec<_>>();
 let mut out=Vec::new();u16le(&mut out,0);u16le(&mut out,1);u16le(&mut out,sizes.len() as u16);
 let mut offset=6+16*sizes.len();for (&s,data) in sizes.iter().zip(&images){out.extend_from_slice(&[s as u8,s as u8,0,0]);u16le(&mut out,1);u16le(&mut out,32);u32le(&mut out,data.len() as u32);u32le(&mut out,offset as u32);offset+=data.len();}
 for data in images{out.extend_from_slice(&data);}out
}
fn main(){
 println!("cargo:rerun-if-changed=src/branding.rs");
 println!("cargo:rerun-if-changed=build.rs");
 println!("cargo:rerun-if-changed=../../branding/venbu-icon.png");
 let path=std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("venbu.ico");
 let bytes=icon();
 std::fs::write(&path,&bytes).expect("write Venbu icon");
 println!("cargo:rerun-if-env-changed=VENBU_ICON_EXPORT");
 if let Some(export)=std::env::var_os("VENBU_ICON_EXPORT"){
  let export=std::path::PathBuf::from(export);
  assert!(export.is_absolute(),"icon export path must be absolute");
  std::fs::create_dir_all(export.parent().expect("icon export parent")).expect("create icon export directory");
  std::fs::write(export,&bytes).expect("export exact embedded Venbu icon");
 }
 #[cfg(windows)] {
  let mut res=winres::WindowsResource::new();
  res.set_icon(path.to_str().expect("UTF-8 icon path")).set("ProductName","Venbu Launcher").set("FileDescription","Venbu Launcher").set("CompanyName","Venbu");
  res.compile().expect("embed Venbu Windows resources");
 }
}
