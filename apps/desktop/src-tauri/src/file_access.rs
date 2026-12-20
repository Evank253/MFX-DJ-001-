use serde::Serialize;
use std::{collections::HashMap, fs::{self,File,OpenOptions}, io::{self,Write}, path::{Path,PathBuf}, sync::Mutex, time::{Duration,Instant}};
use uuid::Uuid;
const TTL:Duration=Duration::from_secs(120);
const EXT:&[&str]=&["wav","aiff","aif","flac","mp3","ogg"];
#[derive(Serialize)] pub struct FileGrantDescriptor{pub grant_id:String,pub display_name:String}
struct Grant{deck:u32,path:PathBuf,expires:Instant}
pub struct FileAuthorizationBroker{cache:PathBuf,grants:Mutex<HashMap<Uuid,Grant>>}

struct StagedFileGuard { path: PathBuf, keep: bool }
impl Drop for StagedFileGuard {
 fn drop(&mut self) {
  if !self.keep { let _ = fs::remove_file(&self.path); }
 }
}

impl FileAuthorizationBroker{
 fn purge_expired(&self) -> Result<(),String> {
  let expired = {
   let mut grants = self.grants.lock().map_err(|_|"Authorization state unavailable.")?;
   let now = Instant::now();
   let ids: Vec<Uuid> = grants.iter()
    .filter_map(|(id, grant)| (grant.expires <= now).then_some(*id))
    .collect();
   ids.into_iter().filter_map(|id| grants.remove(&id).map(|grant| grant.path)).collect::<Vec<_>>()
  };
  for path in expired { let _ = fs::remove_file(path); }
  Ok(())
 }

 pub fn new(cache:PathBuf)->io::Result<Self>{fs::create_dir_all(&cache)?;let cache=fs::canonicalize(cache)?;for e in fs::read_dir(&cache)?{let e=e?;if e.file_name().to_string_lossy().starts_with("mfx-import-"){let t=e.file_type()?;if t.is_file()&&!t.is_symlink(){fs::remove_file(e.path())?;}}}Ok(Self{cache,grants:Mutex::new(HashMap::new())})}
 pub fn issue(&self,selected:&Path,deck:u32)->Result<FileGrantDescriptor,String>{
  if deck>1{return Err("Invalid deck.".into())}
  self.purge_expired()?;
  let ext=selected.extension().and_then(|x|x.to_str()).map(str::to_ascii_lowercase).ok_or("Unsupported audio file.")?;
  if !EXT.contains(&ext.as_str()){return Err("Unsupported audio file type.".into())}
  let before=fs::symlink_metadata(selected).map_err(|_|"Selected file unavailable.")?;
  if before.file_type().is_symlink()||!before.is_file(){return Err("Selection must be a regular file, not a link or directory.".into())}
  let canonical=fs::canonicalize(selected).map_err(|_|"Selected file could not be resolved.")?;
  let mut source=File::open(&canonical).map_err(|_|"Selected file could not be opened.")?;
  let opened=source.metadata().map_err(|_|"Selected file metadata unavailable.")?;
  let path_check=File::open(&canonical).map_err(|_|"Selected file changed during authorization.")?;
  let path_meta=path_check.metadata().map_err(|_|"Selected file metadata unavailable.")?;
  if !opened.is_file()||!path_meta.is_file()||!same_file(&source,&path_check){return Err("Selected file changed during authorization.".into())}
  let id=Uuid::new_v4();let staged_path=self.cache.join(format!("mfx-import-{id}.{ext}"));
  let mut staged_guard = StagedFileGuard { path: staged_path.clone(), keep: false };
  let mut staged=OpenOptions::new().write(true).create_new(true).open(&staged_path).map_err(|_|"Private import staging failed.")?;
  io::copy(&mut source,&mut staged).map_err(|e|format!("Audio staging failed: {e}"))?;
  staged.flush().map_err(|e|format!("Audio staging failed: {e}"))?;
  let after=source.metadata().map_err(|_|"Selected file could not be revalidated.")?;
  let now=File::open(&canonical).map_err(|_|"Selected file changed during import.")?;
  let link=fs::symlink_metadata(selected).map_err(|_|"Selected file changed during import.")?;
  if !same_file(&source,&now)||link.file_type().is_symlink()||after.len()!=opened.len()||after.modified().ok()!=opened.modified().ok(){return Err("Selected file changed during import; select it again.".into())}
  let name=selected.file_name().and_then(|x|x.to_str()).unwrap_or("Audio file").to_string();
  self.grants.lock().map_err(|_|"Authorization state unavailable.")?.insert(id,Grant{deck,path:staged_path,expires:Instant::now()+TTL});
  staged_guard.keep = true;
  Ok(FileGrantDescriptor{grant_id:id.to_string(),display_name:name})
 }
 pub fn consume(&self,token:&str,deck:u32)->Result<PathBuf,String>{
  let id=Uuid::parse_str(token).map_err(|_|"Invalid file authorization.")?;
  let grant=self.grants.lock().map_err(|_|"Authorization state unavailable.")?.remove(&id).ok_or("File authorization is missing, expired, or already used.")?;
  if grant.deck!=deck||grant.expires<=Instant::now(){let _=fs::remove_file(&grant.path);return Err("File authorization is invalid or expired.".into())}
  let m=match fs::symlink_metadata(&grant.path){Ok(m)=>m,Err(_)=>{let _=fs::remove_file(&grant.path);return Err("Authorized import unavailable.".into())}};
  if !m.is_file()||m.file_type().is_symlink(){let _=fs::remove_file(&grant.path);return Err("Authorized import failed validation.".into())}
  let path=match fs::canonicalize(&grant.path){Ok(p)=>p,Err(_)=>{let _=fs::remove_file(&grant.path);return Err("Authorized import failed validation.".into())}};
  if path.parent()!=Some(self.cache.as_path()){let _=fs::remove_file(&grant.path);return Err("Authorized import escaped the application cache.".into())}
  Ok(path)
 }
 pub fn revoke(&self,token:&str)->Result<(),String>{let id=Uuid::parse_str(token).map_err(|_|"Invalid file authorization.")?;if let Some(g)=self.grants.lock().map_err(|_|"Authorization state unavailable.")?.remove(&id){let _=fs::remove_file(g.path);}Ok(())}
 #[cfg(test)] fn expire(&self,token:&str){if let Ok(id)=Uuid::parse_str(token){if let Ok(mut g)=self.grants.lock(){if let Some(x)=g.get_mut(&id){x.expires=Instant::now()-Duration::from_secs(1)}}}}
}
// Compare open file handles rather than path metadata. On Windows this uses the
// stable Win32 handle API; std::os::windows::fs::MetadataExt's file identity
// accessors are still unstable on the stable Rust toolchain used by CI.
#[cfg(unix)]
fn same_file(a:&File,b:&File)->bool{
 use std::os::unix::fs::MetadataExt;
 match (a.metadata(),b.metadata()){(Ok(a),Ok(b))=>a.dev()==b.dev()&&a.ino()==b.ino(),_=>false}
}
#[cfg(windows)]
fn same_file(a:&File,b:&File)->bool{
 use std::{mem::MaybeUninit,os::windows::io::AsRawHandle};
 #[repr(C)]
 struct FileTime{low:u32,high:u32}
 #[repr(C)]
 struct ByHandleFileInformation{
  attributes:u32,creation:FileTime,last_access:FileTime,last_write:FileTime,
  volume_serial:u32,size_high:u32,size_low:u32,links:u32,index_high:u32,index_low:u32,
 }
 #[link(name="Kernel32")]
 unsafe extern "system"{
  fn GetFileInformationByHandle(handle:*mut std::ffi::c_void,info:*mut ByHandleFileInformation)->i32;
 }
 unsafe fn identity(file:&File)->Option<(u32,u32,u32)>{
  let mut info=MaybeUninit::<ByHandleFileInformation>::uninit();
  if GetFileInformationByHandle(file.as_raw_handle(),info.as_mut_ptr())==0{return None}
  let info=info.assume_init();
  Some((info.volume_serial,info.index_high,info.index_low))
 }
 // Failure to retrieve either identity is deliberately a denial.
 unsafe{match(identity(a),identity(b)){(Some(a),Some(b))=>a==b,_=>false}}
}
#[cfg(not(any(unix,windows)))]
fn same_file(a:&File,b:&File)->bool{
 match (a.metadata(),b.metadata()){(Ok(a),Ok(b))=>a.len()==b.len()&&a.modified().ok()==b.modified().ok(),_=>false}
}
#[cfg(test)] mod tests{
 use super::*;use std::io::Write;
 fn root()->PathBuf{let p=std::env::temp_dir().join(format!("mfx-sec-{}",Uuid::new_v4()));fs::create_dir_all(&p).unwrap();p}
 fn audio(p:&Path)->PathBuf{let f=p.join("track.wav");let mut h=File::create(&f).unwrap();h.write_all(b"RIFF-test-audio").unwrap();f}
 #[test]fn open_handle_identity_matches_only_the_same_file(){let r=root();let f=audio(&r);let same=File::open(&f).unwrap();let same_again=File::open(&f).unwrap();let other_path=r.join("other.wav");fs::write(&other_path,b"RIFF-test-audio").unwrap();let other=File::open(other_path).unwrap();assert!(same_file(&same,&same_again));assert!(!same_file(&same,&other));fs::remove_dir_all(r).unwrap()}
 #[test]fn selected_file_is_staged_and_original_is_unchanged(){let r=root();let f=audio(&r);let original=fs::read(&f).unwrap();let b=FileAuthorizationBroker::new(r.join("cache")).unwrap();let g=b.issue(&f,0).unwrap();let staged=b.consume(&g.grant_id,0).unwrap();assert_eq!(fs::read(staged).unwrap(),original);assert_eq!(fs::read(&f).unwrap(),original);assert!(b.consume(&g.grant_id,0).is_err());fs::remove_dir_all(r).unwrap()}
 #[test]fn malformed_and_forged_grants_are_rejected(){let r=root();let b=FileAuthorizationBroker::new(r.join("cache")).unwrap();assert!(b.consume("bad-token",0).is_err());assert!(b.consume(&Uuid::new_v4().to_string(),0).is_err());fs::remove_dir_all(r).unwrap()}
 #[test]fn grants_are_deck_bound_and_one_use(){let r=root();let f=audio(&r);let b=FileAuthorizationBroker::new(r.join("cache")).unwrap();let g=b.issue(&f,0).unwrap();assert!(b.consume(&g.grant_id,1).is_err());assert!(b.consume(&g.grant_id,0).is_err());fs::remove_dir_all(r).unwrap()}
 #[test]fn revoked_and_expired_grants_are_rejected(){let r=root();let f=audio(&r);let b=FileAuthorizationBroker::new(r.join("cache")).unwrap();let g=b.issue(&f,0).unwrap();b.revoke(&g.grant_id).unwrap();assert!(b.consume(&g.grant_id,0).is_err());let h=b.issue(&f,0).unwrap();b.expire(&h.grant_id);assert!(b.consume(&h.grant_id,0).is_err());fs::remove_dir_all(r).unwrap()}
 #[test]fn unsupported_files_and_symlink_selections_are_rejected(){let r=root();let f=r.join("notes.txt");fs::write(&f,b"text").unwrap();let b=FileAuthorizationBroker::new(r.join("cache")).unwrap();assert!(b.issue(&f,0).is_err());#[cfg(unix)]{use std::os::unix::fs::symlink;let a=audio(&r);let l=r.join("link.wav");symlink(a,&l).unwrap();assert!(b.issue(&l,0).is_err());}fs::remove_dir_all(r).unwrap()}
}
