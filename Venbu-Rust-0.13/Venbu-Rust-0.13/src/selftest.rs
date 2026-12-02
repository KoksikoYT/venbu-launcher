use std::{fs,io::{Read,Cursor},path::{Path,PathBuf}};
type R<T>=Result<T,Box<dyn std::error::Error>>;
const TARGETS:&[&str]=&["1.20.6","1.21","1.21.1","1.21.2","1.21.3","1.21.4"];
fn check_jar(input:impl Read+std::io::Seek,version:&str)->R<()>{
 let mut z=zip::ZipArchive::new(input)?;
 let meta:serde_json::Value={let f=z.by_name("fabric.mod.json")?;serde_json::from_reader(f.take(1024*1024))?};
 if meta["id"]!="venbu_core"||meta["version"]!="1.0.1"||meta["depends"]["minecraft"]!=version{return Err("Invalid Core metadata".into())}
 let config:serde_json::Value={let f=z.by_name("venbu.mixins.json")?;serde_json::from_reader(f.take(1024*1024))?};
 let mixins=["RenderMixin","DebugHudMixin","ChunkUploadMixin","WorldRenderScopeMixin"];
 if config["package"]!="pl.venbu.core.mixin"||config["plugin"]!="pl.venbu.core.CoreMixinPlugin"||config["client"].as_array().is_none_or(|a|a.len()!=mixins.len()||mixins.iter().any(|m|!a.iter().any(|v|v.as_str()==Some(*m)))){return Err("Unsafe Core mixin namespace".into())}
 for name in z.file_names(){if let Some(class)=name.strip_prefix("pl/venbu/core/mixin/").and_then(|n|n.strip_suffix(".class")){if !mixins.contains(&class){return Err("Runtime helper in reserved mixin package".into())}}}
 for (prefix,classes) in [("pl/venbu/core/mixin/",&mixins[..]),("pl/venbu/core/",&["AdaptivePolicy","FrameController","AdaptiveGuard","ModulePolicy","MetricsReporter","ChunkUploadBudget","CoreMixinPlugin","RenderProfiler","MemoryMonitor","OptionOverride"][..])]{
  for class in classes{let name=format!("{prefix}{class}.class");let mut f=z.by_name(&name)?;let mut magic=[0u8;4];f.read_exact(&mut magic)?;
   if magic!=[0xca,0xfe,0xba,0xbe]{return Err("Invalid Core class".into())}
  }
 }
 Ok(())
}
pub fn run()->R<()>{
 let exe=std::env::current_exe()?;let parent=exe.parent().ok_or("Missing launcher parent")?;
 check_jar(Cursor::new(include_bytes!("../core/build/libs/venbu-core-1.0.1.jar")),"1.21.4")?;
 let core=parent.join("core-versions");
 if core.exists(){for v in TARGETS{check_jar(fs::File::open(core.join(format!("venbu-core-{v}.jar")))?,v)?;}}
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

#[cfg(test)]mod tests{use super::*;#[test]fn embedded_core_namespace_is_valid(){check_jar(Cursor::new(include_bytes!("../core/build/libs/venbu-core-1.0.1.jar")),"1.21.4").unwrap();}}
