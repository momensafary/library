//! ZLibrary Kindle LIPC daemon bootstrap.
//! This daemon owns persistent state and the command queue. Z-Library network
//! operations are intentionally isolated behind the Engine trait; see PORTING_STATUS.md.
use std::{ffi::{c_char,c_int,c_void,CString}, fs, path::Path, sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}}, thread, time::Duration};
use serde::{Deserialize,Serialize};
const SERVICE:&str="org.elinova.zlibraryd";
const APP_DIR:&str="/mnt/us/zlibrary";
const STATUS_DIR:&str="/var/local/mesquite/zlibrary";
const STATUS:&str="/var/local/mesquite/zlibrary/status.json";
const LIPC_OK:c_int=0; const LIPC_INVALID:c_int=12;
type Handle=*mut c_void; type Callback=extern "C" fn(Handle,*const c_char,*mut c_void,*mut c_void)->c_int;
#[link(name="lipc")] extern "C" { fn LipcOpenEx(s:*const c_char,code:*mut c_int)->Handle; fn LipcClose(h:Handle)->c_int; fn LipcRegisterStringProperty(h:Handle,p:*const c_char,g:Option<Callback>,s:Option<Callback>,d:*mut c_void)->c_int; }
#[derive(Serialize,Deserialize,Clone)] struct State { version:String, connected:bool, busy:bool, last_action:String, last_error:Option<String>, results:Vec<serde_json::Value>, favorites:Vec<String>, downloads:Vec<serde_json::Value>, message:String }
impl Default for State { fn default()->Self { Self{version:"0.1.0-scaffold".into(),connected:false,busy:false,last_action:"idle".into(),last_error:None,results:vec![],favorites:vec![],downloads:vec![],message:"Daemon online. Z-Library engine port is not yet complete.".into()} } }
static RUN:AtomicBool=AtomicBool::new(true);
static STATE:Mutex<Option<Arc<Mutex<State>>>>=Mutex::new(None);
unsafe fn write_prop(value:*mut c_void,data:*mut c_void,s:&str)->c_int { if value.is_null()||data.is_null(){return LIPC_INVALID;} let cap=&mut *(data as *mut usize); let need=s.len()+1; if need>*cap {*cap=need; return 10;} std::ptr::copy_nonoverlapping(s.as_ptr(),value as *mut u8,s.len()); *((value as *mut u8).add(s.len()))=0; LIPC_OK }
unsafe fn read_prop(value:*mut c_void)->Option<String>{ if value.is_null(){None}else{Some(std::ffi::CStr::from_ptr(value as *const c_char).to_string_lossy().into_owned())} }
fn state()->Arc<Mutex<State>> { STATE.lock().unwrap().as_ref().unwrap().clone() }
fn save(){ let s=state(); let guard=s.lock().unwrap(); let _=fs::create_dir_all(STATUS_DIR); let tmp=format!("{}.tmp",STATUS); if let Ok(data)=serde_json::to_vec(&*guard){if fs::write(&tmp,data).is_ok(){let _=fs::rename(tmp,STATUS);}} }
extern "C" fn status_get(_:Handle,_:*const c_char,v:*mut c_void,d:*mut c_void)->c_int { let s=state(); let g=s.lock().unwrap(); let json=serde_json::to_string(&*g).unwrap_or_else(|_|"{}".into()); unsafe{write_prop(v,d,&json)} }
extern "C" fn info_get(_:Handle,_:*const c_char,v:*mut c_void,d:*mut c_void)->c_int { unsafe{write_prop(v,d,"ZLibrary daemon 0.1.0") } }
extern "C" fn cmd_set(_:Handle,_:*const c_char,v:*mut c_void,_:*mut c_void)->c_int { let Some(raw)=(unsafe{read_prop(v)}) else{return LIPC_INVALID}; let parsed:serde_json::Value=match serde_json::from_str(&raw){Ok(v)=>v,Err(e)=>{let s=state();let mut g=s.lock().unwrap();g.last_error=Some(format!("Invalid command JSON: {e}"));save();return LIPC_INVALID;}}; let op=parsed.get("op").and_then(|v|v.as_str()).unwrap_or("unknown").to_string(); {let s=state();let mut g=s.lock().unwrap();g.last_action=op.clone();g.busy=false;g.message=format!("Command received: {op}. Engine implementation pending.");g.last_error=Some("This build is an integration scaffold; Z-Library API operations have not yet been ported from the KOReader Lua modules.".into());} save(); LIPC_OK }
extern "C" fn exit_set(_:Handle,_:*const c_char,_:*mut c_void,_:*mut c_void)->c_int { RUN.store(false,Ordering::SeqCst); LIPC_OK }
fn register(h:Handle,name:&str,get:Option<Callback>,set:Option<Callback>){let n=CString::new(name).unwrap(); unsafe{LipcRegisterStringProperty(h,n.as_ptr(),get,set,std::ptr::null_mut());}}
fn main(){ let _=fs::create_dir_all(APP_DIR);let _=fs::create_dir_all(format!("{APP_DIR}/var"));let _=fs::create_dir_all(format!("{APP_DIR}/downloads")); *STATE.lock().unwrap()=Some(Arc::new(Mutex::new(State::default()))); let service=CString::new(SERVICE).unwrap();let mut code=0;let h=unsafe{LipcOpenEx(service.as_ptr(),&mut code)};if h.is_null(){eprintln!("LipcOpenEx failed: {code}");std::process::exit(1);} register(h,"status",Some(status_get),None);register(h,"info",Some(info_get),None);register(h,"cmd",None,Some(cmd_set));register(h,"exit",None,Some(exit_set));save(); while RUN.load(Ordering::SeqCst){thread::sleep(Duration::from_millis(500));} save();unsafe{LipcClose(h);}}
