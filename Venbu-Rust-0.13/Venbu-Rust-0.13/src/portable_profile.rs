use super::{App,Config,egui,ui_shell};
use serde::{Serialize,Deserialize};
use std::{fs,io::{Read,Write},path::Path};
const MAX_PROFILE:u64=16*1024;
fn default_accent()->[u8;3]{[255,195,22]}
fn default_background()->[u8;3]{[17,18,20]}
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Profile{schema:u8,mc:String,loader:String,ram:u32,smart_ram:bool,zgc:bool,profile:usize,apply_profile_on_launch:bool,theme:u8,#[serde(default="default_accent")] theme_accent:[u8;3],#[serde(default="default_background")] theme_background:[u8;3]}
impl Profile{
 pub(crate) fn capture(c:&Config)->Self{Self{schema:1,mc:c.mc.clone(),loader:if c.neo{"neoforge"}else if c.forge{"forge"}else if c.quilt{"quilt"}else if c.fabric{"fabric"}else{"vanilla"}.to_owned(),ram:c.ram,smart_ram:c.smart_ram,zgc:c.zgc,profile:c.profile,apply_profile_on_launch:c.apply_profile_on_launch,theme:c.theme,theme_accent:c.theme_accent,theme_background:c.theme_background}}
 pub(crate) fn validate(&self)->Result<(),String>{if self.schema!=1||self.mc.is_empty()||self.mc.len()>80||!self.mc.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'|b'+'))||self.mc=="."||self.mc==".."||!(2..=16).contains(&self.ram)||self.profile>3||self.theme>4||!matches!(self.loader.as_str(),"vanilla"|"fabric"|"quilt"|"forge"|"neoforge"){return Err("Invalid or unsupported Venbu profile.".into())}Ok(())}
 pub(crate) fn apply(self,c:&mut Config)->Result<(),String>{self.validate()?;c.mc=self.mc;c.fabric=self.loader=="fabric";c.quilt=self.loader=="quilt";c.forge=self.loader=="forge";c.neo=self.loader=="neoforge";c.ram=self.ram;c.smart_ram=self.smart_ram;c.zgc=self.zgc;c.profile=self.profile;c.apply_profile_on_launch=self.apply_profile_on_launch;c.theme=self.theme;c.theme_accent=self.theme_accent;c.theme_background=self.theme_background;Ok(())}
}
fn export(path:&Path,c:&Config)->Result<(),String>{
 let p=Profile::capture(c);p.validate()?;let data=serde_json::to_vec_pretty(&p).map_err(|e|e.to_string())?;
 let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).ok_or("Invalid output path")?;
 let mut temp=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;
 temp.write_all(&data).map_err(|e|e.to_string())?;temp.as_file().sync_all().map_err(|e|e.to_string())?;
 temp.persist_noclobber(path).map_err(|e|e.to_string())?;Ok(())
}
fn export_snapshot(dir:&Path,c:&Config)->Result<std::path::PathBuf,String>{
 if !crate::mod_library::plain(dir).is_ok_and(|m|m.is_dir()){return Err("Select a regular destination folder.".into())}
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let path=dir.join(format!("venbu-profile-{stamp}.json"));export(&path,c)?;Ok(path)
}
fn import(path:&Path)->Result<Profile,String>{
 if !crate::mod_library::plain(path).is_ok_and(|m|m.is_file()&&m.len()<=MAX_PROFILE){return Err("Profile must be a regular JSON file up to 16 KiB.".into())}
 let mut bytes=Vec::new();fs::File::open(path).map_err(|e|e.to_string())?.take(MAX_PROFILE+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
 if bytes.len() as u64>MAX_PROFILE{return Err("Profile is too large.".into())}
 let p:Profile=serde_json::from_slice(&bytes).map_err(|e|e.to_string())?;p.validate()?;Ok(p)
}
pub(super) fn show(app:&mut App,ui:&mut egui::Ui,ctx:&egui::Context){
 ui_shell::panel(ui,|ui|{
  ui.heading("Profile Sharing");
  ui.label("Przenośne ustawienia: wersja gry, loader, RAM, profil wydajności i akcent UI. Bez kont, tokenów, modów, światów i ścieżek lokalnych.");
  ui.horizontal_wrapped(|ui|{
   if ui.button("Eksportuj profil").clicked(){if let Some(path)=rfd::FileDialog::new().set_file_name("venbu-profile.json").add_filter("Venbu JSON",&["json"]).save_file(){app.status=export(&path,&app.cfg).map(|_|"Zapisano profil (bez nadpisywania plików).".into()).unwrap_or_else(|e|e);app.status_open=true;}}
   if ui.add_enabled(app.import_idle(),egui::Button::new("Importuj ustawienia")).on_hover_text("Zastępuje tylko ustawienia wymienione powyżej; nie kopiuje plików gry.").clicked(){if let Some(path)=rfd::FileDialog::new().add_filter("Venbu JSON",&["json"]).pick_file(){match import(&path).and_then(|p|p.apply(&mut app.cfg)){Ok(())=>{app.reset_mods();app.save();crate::apply_config_theme(ctx,&app.cfg);app.status=if app.settings_error.is_none(){"Zaimportowano ustawienia profilu.".into()}else{"Profil wczytany, ale zapis ustawień nie powiódł się.".into()};},Err(e)=>app.status=e}app.status_open=true;}}
  });
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("Custom Themes · akcent kontrolek");let old=app.cfg.theme;
  ui.horizontal_wrapped(|ui|{for (i,label) in ["Venbu Gold","Ocean Blue","Amethyst","Emerald","Własny"].into_iter().enumerate(){ui.selectable_value(&mut app.cfg.theme,i as u8,label);}});
  let mut changed=old!=app.cfg.theme;if app.cfg.theme==4{ui.horizontal(|ui|{ui.label("Akcent");changed|=ui.color_edit_button_srgb(&mut app.cfg.theme_accent).changed();ui.label("Tło");changed|=ui.color_edit_button_srgb(&mut app.cfg.theme_background).changed();});}if changed{crate::apply_config_theme(ctx,&app.cfg);app.save();ctx.request_repaint();}
  ui.label("Motywy zmieniają tło paneli i kontrolki; logo i część elementów marki pozostają złote. Motyw można przenosić przez eksport profilu.");
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("Smart FPS");
  let old=app.cfg.core.target_fps;
  egui::ComboBox::from_id_salt("smart-fps-target").selected_text(if old==0{"Auto (monitor)".to_owned()}else{format!("{old} FPS")}).show_ui(ui,|ui|{
   for target in [0u16,30,60,90,120,144,165,180,240,300,360]{ui.selectable_value(&mut app.cfg.core.target_fps,target,if target==0{"Auto (monitor)".to_owned()}else{format!("{target} FPS")});}
  });
  if old!=app.cfg.core.target_fps{app.save();}
  ui.label("Cel adaptacji Core, nie gwarancja FPS ani zmiana limitu gry. Dotyczy obsługiwanych wersji Fabric w profilu Najwięcej FPS.");
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("CurseForge");
  ui.label("Oficjalne API: CURSEFORGE_API_KEY. Wyszukuj po nazwie lub instaluj zgodne wydania według ID projektu. Pliki z zablokowaną dystrybucją nie są pobierane.");
  ui.horizontal_wrapped(|ui|{
   ui.text_edit_singleline(&mut app.curse_query);
   if ui.add_enabled(app.import_idle(),egui::Button::new("Szukaj w CurseForge")).clicked(){
    let query=app.curse_query.clone();let mc=app.cfg.mc.clone();let loader=if app.cfg.neo{"neoforge"}else if app.cfg.forge{"forge"}else if app.cfg.quilt{"quilt"}else if app.cfg.fabric{"fabric"}else{"vanilla"};
    app.operation(ctx,"CurseForge search…",move||crate::curseforge::search(&query,&mc,loader));
   }
   if ui.button("Otwórz CurseForge").clicked(){ctx.open_url(egui::OpenUrl::new_tab("https://www.curseforge.com/minecraft/mc-mods"));}
  });
  ui.horizontal_wrapped(|ui|{ui.label("ID projektu");ui.text_edit_singleline(&mut app.curse_project);if ui.add_enabled(app.import_idle(),egui::Button::new("Zainstaluj z zależnościami")).clicked(){let project=app.curse_project.trim().parse::<u64>();let dir=app.cfg.active();let mc=app.cfg.mc.clone();let loader=if app.cfg.neo{"neoforge"}else if app.cfg.forge{"forge"}else if app.cfg.quilt{"quilt"}else if app.cfg.fabric{"fabric"}else{"vanilla"};match project{Ok(id) if id>0=>app.operation(ctx,"CurseForge install…",move||crate::curseforge::install(&dir,&mc,loader,id)),_=>{app.status="Nieprawidłowe ID projektu".into();app.status_open=true;}}}
  });
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("Venbu Cloud · folder synchronizowany");
  ui.label("Ręczne migawki profilu w wybranym folderze synchronizowanym przez użytkownika. Nie jest to hostowana usługa Venbu Cloud. Odtwarzanie przez Importuj ustawienia.");
  if ui.button("Zapisz migawkę profilu w folderze").clicked(){
   if let Some(dir)=rfd::FileDialog::new().pick_folder(){app.status=export_snapshot(&dir,&app.cfg).map(|p|format!("Zapisano migawkę profilu: {}",p.display())).unwrap_or_else(|e|e);app.status_open=true;}
  }
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  crate::share_mods::controls(app,ui,ctx);
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{crate::cloud::controls(app,ui,ctx);});
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("Auto Mod Update");
  if ui.add_enabled(app.import_idle(),egui::Checkbox::new(&mut app.cfg.auto_update_mods,"Aktualizuj kompatybilne zwykłe mody przed startem")).changed(){app.save();}
  ui.label("Domyślnie wyłączone. Tylko własne instancje Venbu, Modrinth, maksymalnie trzy projekty na cykl; kopia poprzedniego JAR-a i kontrola zależności.");
  if ui.add_enabled(app.import_idle(),egui::Button::new("Aktualizuj teraz")).clicked(){let dir=app.cfg.active();let mc=app.cfg.mc.clone();let loader=if app.cfg.neo{"neoforge"}else if app.cfg.forge{"forge"}else if app.cfg.quilt{"quilt"}else if app.cfg.fabric{"fabric"}else{"vanilla"};app.operation(ctx,"Auto Mod Update…",move||crate::engine::update_ordinary_mods(&dir,&mc,loader).map_err(|e|e.to_string()));}
 });
 ui.add_space(8.);
 ui_shell::panel(ui,|ui|{
  ui.heading("Safe Mode · zwykłe mody");
  ui.label("Wyłącza zwykłe aktywne mody po utworzeniu kopii. Zarządzany Core i FPS Pack nie są usuwane. Przywracanie przez zakładkę Mody lub kopię zapasową.");
  if ui.add_enabled(app.import_idle(),egui::Button::new("Utwórz kopię i wyłącz zwykłe mody")).clicked(){let dir=app.cfg.active();app.operation(ctx,"Safe Mode…",move||crate::mod_library::disable_ordinary_for_diagnostics(&dir).map_err(|e|e.to_string()));}
 });
}
#[cfg(test)]mod tests{use super::*;#[test]fn profile_has_no_paths_or_secrets_and_roundtrips(){let mut c=Config::default();c.client_id="PRIVATE".into();c.theme=2;let d=tempfile::tempdir().unwrap();let p=d.path().join("profile.json");export(&p,&c).unwrap();assert!(export(&p,&c).is_err());let raw=fs::read_to_string(&p).unwrap();assert!(!raw.contains("PRIVATE"));assert!(!raw.contains("instance"));let mut other=Config::default();other.client_id="UNCHANGED".into();import(&p).unwrap().apply(&mut other).unwrap();assert_eq!(other.client_id,"UNCHANGED");assert_eq!(other.theme,2);}#[test]fn rejects_invalid_profiles(){let mut p=Profile::capture(&Config::default());p.mc="../bad".into();assert!(p.validate().is_err());p.mc="1.21.4".into();p.ram=99;assert!(p.validate().is_err());}}
