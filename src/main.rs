use actix_web::{web, middleware::Logger, http, HttpRequest, Error, Responder, App, HttpServer};
use actix_multipart::form::{tempfile::TempFileConfig, MultipartFormConfig};
use actix_cors::Cors;
use actix_web_static_files::ResourceFiles;
use actix_session::{SessionMiddleware, storage::CookieSessionStore};
use actix_web::cookie::Key;
use actix_web_actors::ws;
use actix_files as actix_fs;
use std::env;
use sqlx::PgPool;
use byte_unit::Byte;
use anyhow::Result;

mod middleware;
mod app;

use init::create_initial_folders;
use util::wssession::WsChatSession;
use util::middleware::ContentLengthLimiter;
use app::users::controller::{create_user, login, list_user, update_user, delete_user};
use app::admin::controller::{gen3, admin_auth, create_admin, list_admin};

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

pub async fn chat_ws(req: HttpRequest, stream: web::Payload) -> Result<impl Responder, Error> {
    ws::start(WsChatSession::default(), &req, stream).map_err(Error::from)
}

fn session_middleware() -> SessionMiddleware<CookieSessionStore> {
    SessionMiddleware::builder(CookieSessionStore::default(), Key::from(&[0; 64]))
        .build()
}

#[derive(Clone)]
struct AppState {
    db: PgPool,
    jwt_secret: String,
}

#[actix_web::main]
async fn main() -> Result<()> {
    let config_folder = "conf".to_string();
    let media_folder = "media".to_string();
    let public_folder = "public".to_string();
    let mut folders = Vec::new();
    folders.push(&config_folder);
    folders.push(&media_folder);
    folders.push(&public_folder);
    create_initial_folders(&folders);

    env_logger::init_from_env(env_logger::Env::new().default_filter_or("debug"));

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPool::connect(&database_url).await?;

    let state = AppState { 
        db: pool,
        jwt_secret: "your-secret-key".to_string(),
    };

    HttpServer::new(move || {
        let website = generate();
        let admin = generate();
        let login_page = generate();
        let users = generate();
        let devices = generate();
        let payments = generate();
        let dashboard = generate();
        let setup = generate();
        let license = generate();
        let signup = generate();
        
        App::new()
            .app_data(web::Data::new(state.clone()))
            .wrap(Logger::default())
            .wrap(Logger::new("%a %{User-Agent}i"))
            .wrap(session_middleware())
            .wrap(ContentLengthLimiter::new(Byte::parse_str("100 GB", true).unwrap()))
            .wrap(
                Cors::default()
                    .allowed_origin("http://localhost:9991")
                    .allowed_origin("http://localhost:5174")
                    .allowed_origin("https://outgoing-terrapin-guided.ngrok-free.app")
                    .send_wildcard()
                    .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
                    .allowed_headers(vec![http::header::AUTHORIZATION, http::header::ACCEPT])
                    .allowed_header(http::header::CONTENT_TYPE)
                    .max_age(3600),
            )
            .app_data(TempFileConfig::default().directory("./tmp"))
            .app_data(MultipartFormConfig::default().total_limit(1024 * 1024 * 1024 * 100))
            .app_data(web::PayloadConfig::new(1024 * 1024 * 1024 * 100))
            .service(web::resource("/ws").to(chat_ws))
            
            .service(
                web::scope("/api/v1/users")
                    .service(create_user)
                    .service(login)
                    .service(list_user)
                    .service(update_user)
                    .service(delete_user)
            )
            .service(
                web::scope("/api/v1/admin")
                    .service(admin_auth)
                    .service(gen3)
                    .service(list_admin)
                    .service(create_admin)
            )
            .service(actix_fs::Files::new("/media", media_folder.to_string()))
            .service(actix_fs::Files::new("/data", public_folder.to_string()))
            .service(ResourceFiles::new("/admin", admin))
            .service(ResourceFiles::new("/dashboard", dashboard))
            .service(ResourceFiles::new("/devices", devices))
            .service(ResourceFiles::new("/payments", payments))
            .service(ResourceFiles::new("/setup", setup))
            .service(ResourceFiles::new("/login", login_page))
            .service(ResourceFiles::new("/license", license))
            .service(ResourceFiles::new("/signup", signup))
            .service(ResourceFiles::new("/", website))
    })
    .bind(("0.0.0.0", 9991))?
    .run()
    .await?; 

    Ok(())
}