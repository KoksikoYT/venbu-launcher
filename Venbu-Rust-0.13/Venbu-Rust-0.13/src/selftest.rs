use std::{fs,io::{Read,Cursor},path::{Path,PathBuf}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const TARGETS:&[&str]=&["1.20.6","1.21","1.21.1","1.21.2","1.21.3","1.21.4"];
fn check_jar(input:impl Read+std::io::Seek,version:&str)->R<()>{
 let mut z=zip::ZipArchive::new(input)?;
 let meta:serde_json::Value={let f=z.by_name("fabric.mod.json")?;serde_json::from_reader(f.take(1024*1024))?};
 if meta["id"]!="venbu_core"||meta["version"]!="1.5.2"||meta["depends"]["minecraft"]!=version{return Err("Invalid Core metadata".into())}
 for class in ["CrashReportMixin","RenderMixin","DebugHudMixin","AdaptivePolicy","FrameController","AdaptiveGuard","ModulePolicy","MetricsReporter","ChunkUploadBudget","ChunkUploadMixin","WorldRenderScopeMixin","CoreMixinPlugin","PerformanceCoordinator","WorkBudget","VramMonitor","LastLookup","SpriteLookupMixin","ParticleSpriteMixin","OcclusionManager"]{
  let name=format!("pl/venbu/core/{class}.class");let mut f=z.by_name(&name)?;let mut magic=[0u8;4];f.read_exact(&mut magic)?;
  if magic!=[0xca,0xfe,0xba,0xbe]{return Err("Invalid Core class".into())}
 }
 Ok(())
}
pub fn run()->R<()>{
 let exe=std::env::current_exe()?;let parent=exe.parent().ok_or("Missing launcher parent")?;
 check_jar(Cursor::new(include_bytes!("../core/build/libs/venbu-core-1.5.2.jar")),"1.21.4")?;
 let core=parent.join("core-versions");
 if core.exists(){for v in TARGETS{check_jar(fs::File::open(core.join(format!("venbu-core-{v}.jar")))?,v)?;}}
 let mut agent=zip::ZipArchive::new(Cursor::new(include_bytes!("../core/build/libs/venbu-universal-agent.jar")))?;
 {let mut manifest=String::new();agent.by_name("META-INF/MANIFEST.MF")?.take(8192).read_to_string(&mut manifest)?;if !manifest.contains("Premain-Class: pl.venbu.universal.UniversalAgent"){return Err("Missing universal agent manifest".into())}}
 {let mut f=agent.by_name("pl/venbu/universal/UniversalAgent.class")?;let mut header=[0u8;8];f.read_exact(&mut header)?;if header[..4]!=[0xca,0xfe,0xba,0xbe]||u16::from_be_bytes([header[6],header[7]])!=52{return Err("Universal Core must target Java 8".into())}}
 let data=serde_json::to_vec(&crate::Config::default())?;let _:crate::Config=serde_json::from_slice(&data)?;
 if data.len()>2*1024*1024{return Err("Default settings too large".into())}
 Ok(())
}
pub fn export_notices(base:&Path)->R<PathBuf>{
 let root=base.join("licenses");fs::create_dir_all(&root)?;
 fs::write(root.join("LICENSE.txt"),include_str!("../../../LICENSE"))?;
 fs::write(root.join("THIRD_PARTY_NOTICES.md"),include_str!("../../../THIRD_PARTY_NOTICES.md"))?;
 fs::write(root.join("RESOLVED_RUST_NOTICES.txt"),include_str!("resolved_notices.txt"))?;
 Ok(root)
}
