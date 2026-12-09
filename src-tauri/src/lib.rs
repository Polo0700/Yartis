use aes_gcm::aead::generic_array::GenericArray;
use futures_util::stream::SplitSink;
use tauri::menu::NativeIcon::UserGroup;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use std::path::Path;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use aes_gcm::{aead::{Aead, KeyInit}, Aes256Gcm};
use futures_util::{SinkExt, StreamExt};
use rand::RngCore;
use std::fs::File;
use tokio::net::TcpStream;
use futures_util::stream::SplitStream;
use tauri::{Emitter, Manager};
use tokio::time::{sleep, Duration};
use argon2::{
  password_hash::{
    rand_core::OsRng,
    PasswordHash,PasswordHasher, PasswordVerifier, SaltString
  },
  Argon2
};
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![ping, send_to_python, save_password])
    .plugin(tauri_plugin_shell::init())
    .plugin(tauri_plugin_os::init())
    .setup(|app| {
      let ruta = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
      let python_path = {
        let venv      = ruta.join(".venv").join("Scripts").join("pythonw.exe");
        let venv_exe  = ruta.join(".venv").join("Scripts").join("python.exe");
        if venv.exists() { venv }
        else if venv_exe.exists() { venv_exe }
        else { Path::new("pythonw").to_path_buf() }
      };
      match Command::new(&python_path)
        .arg("-m")
        .arg("core.server")
        .current_dir(&ruta)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
      {
        Ok(mut child) => {
          let stdout = child.stdout.take();
          let stderr = child.stderr.take();
          tauri::async_runtime::spawn(async move {
            if let Some(out) = stdout {
              let reader = BufReader::new(out);
              for line in reader.lines() {
                if let Ok(texto) = line {
                  print!("{}", texto);
                  std::io::stdout().flush().ok();
                }
              }
            }
          });
          tauri::async_runtime::spawn(async move {
            if let Some(err) = stderr {
              let reader = BufReader::new(err);
              for line in reader.lines() {
                if let Ok(texto) = line {
                  eprint!("{}", texto);
                }
              }
            }
          });
        }
        Err(e) => {
          eprintln!("Error al lanzar Python: {:?}", e);
        }
      }

      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      let handle = app.handle().clone();
      tauri::async_runtime::spawn(async move {
        // tomar la conexion 
        let connect = loop { 
          match connect_websocket(handle.clone()).await{ 
            Ok(con) => break con,
            Err(e) => {
              eprint!("cannot connect {}, we are retrying",e);
              sleep(Duration::from_secs(1)).await;
            }
          }
        };
        let connect = Arc::new(Mutex::new(connect));
        handle.manage(connect.clone());

        loop {
          let mut c = connect.lock().await;
          c.forward_to_frontend().await;
        }
      });
      Ok(())
      // darle un espacio
      // abrirla usando connection
      // -para abrir la connection ocupo llamar la funcion de connection
      // -despues ya es todo pq la funcion por si sola ya hace las conexiones y las guarda en el struct
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
type WsSink = SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>;
type WsStream = SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>;
struct Connect {
  escritura: WsSink, 
  lectura: WsStream,
  handle: tauri::AppHandle,
}
  async fn connect_websocket(handle: tauri::AppHandle)->Result<Connect, String>{
    let ws = match connect_async("ws://localhost:8765").await{
      Ok((con,_res) ) => con,
      Err(e) => return Err(format!("cannot connect: {}",e)),
    };
    let (send, get) = ws.split();
    Ok(Connect{
      escritura: send, 
      lectura: get,
      handle: handle,
    })
  }
#[tauri::command]
fn ping() -> String {
  "pong".to_string()
}
impl Connect {

  async fn send_text(&mut self, msg:Message)-> Result<(), String>{
    self.escritura.send(msg).await.map_err(|e| format!("Error al enviar mensaje: {}", e))
  }
  async fn forward_to_frontend(&mut self){
    while let Some(msg) = self.lectura.next().await{
      if let Ok(Message::Text(texto)) = msg {
        let texto_string = texto.to_string();
        if let Err(e) = self.handle.emit("message", texto_string){
          eprint!("Error al enviar mensaje: {}",e);
        }
      }
    }
  }
}
#[tauri::command]
async fn send_to_python(estado: tauri::State<'_, Arc<Mutex<Connect>>>, msg: String) -> Result<(), String> {
  let mut conn = estado.lock().await;
  conn.send_text(Message::Text(msg.into())).await.map_err(|e| format!("Error al enviar mensaje: {}", e))?;
  Ok(())
}
struct PasswordManager{
  password: String,
  user: String,
  aes_key: Vec<u8>,
  stored_hash: String,
  stored_encrypted: Vec<u8>,
}
impl PasswordManager {
  fn new(user: String) -> Self {
    Self {
      password: String::new(),
      user: user,
      aes_key: Vec::new(),
      stored_hash: String::new(),
      stored_encrypted: Vec::new(),
    }
  }
  fn save_user(&mut self, password: String, user: String) {
    self.password = password.clone();
    self.user = user.clone();
  }
  fn hash_password(&mut self) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(self.password.as_bytes(), &salt).map_err(|e| format!("Error al hashear: {}", e))?.to_string();
    self.stored_hash = hash.clone();
    println!("datos recibidos: {}", hash);
    Ok(hash)
  }
  fn verify_password(&mut self) -> Result<bool, String> {
    let argon2 =Argon2::default();
    let parsed = PasswordHash::new(&self.stored_hash).map_err(|e| format!("Error al leer hash: {}", e))?;
    Ok(argon2.verify_password(self.password.as_bytes(), &parsed).is_ok())
  }
  fn generate_aes_key(&mut self) -> Result<Vec<u8>, String>{
    let mut key = vec![0u8; 32];
    OsRng.fill_bytes(&mut key);
    self.aes_key = key.clone();
    Ok(key)
  }
  fn generate_nonce(&mut self) -> Result<[u8; 12], String>{
    let mut nonce= [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    Ok(nonce)
    }
  fn encrypt_password(&mut self) -> Result<Vec<u8>, String>{
    let nonce = self.generate_nonce()?;
    let nonce_ga = GenericArray::from_slice(&nonce);
    let key = &self.aes_key[..];
    let cipher = Aes256Gcm:: new_from_slice(key).map_err(|e| format!("Error key: {}", e))?;
    let encrypted = cipher.encrypt(nonce_ga, self.password.as_bytes()).map_err(|e| format!("Error Encrypt {}",e))?;
    let mut resultado= Vec::new();
    resultado.extend_from_slice(&nonce);
    resultado.extend_from_slice(&self.aes_key);
    resultado.extend_from_slice(&encrypted);
    Ok(resultado)
  }
  fn save_password_file(&mut self) -> Result<Vec<u8>, String>{
    let ruta=Path::new("config").join("users").join(&self.user).join("password");
    let data = self.encrypt_password().map_err(|e|format!("Data not upload by {}",e))?;
    let mut file = File::create(&ruta).map_err(|e| format!("File not created by {}", e))?;
    file.write_all(&data).map_err(|e| format!("File couldn't be written {}", e))?;
    Ok(data)
  }
  // fn decrypt_password(&mut self) -> Result<Vec<u8>, String>{
  //   println!("decrypting password for user: {}", self.user);
  // }
}
#[tauri::command]
async fn save_password(estado: tauri::State<'_, Arc<Mutex<PasswordManager>>>, password: String, usuario: String)->Result< (),String> {
  let mut manager = estado.lock().await;
  manager.save_user(password, usuario);
  let pass=manager.hash_password().map_err(|e| format!("Error al iniciar picker: {}", e));
  let aes_key=manager.generate_aes_key().map_err(|e| format!("Error al generar pickerk: {}", e));
  let nonce = manager.generate_nonce().map_err(|e| format!("Error al generar el nonce {}", e));
  manager.save_password_file().map_err(|e| format!("Error al guardar archivo: {}", e));
  Ok(())
}
