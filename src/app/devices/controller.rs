use actix_web::{
    get,post,  
    web::{Data,Json},
    Responder, HttpResponse
};
use crate::app::devices::model::{CreateDevice,Device,Response,ResponseData,get_all_devices};
use crate::AppState;
use bcrypt::{DEFAULT_COST, hash}; 
use log::{debug};

#[get("/devices/list")]
pub async fn list_devices(state:Data<AppState>) -> impl Responder {
    let devices =  get_all_devices(&state.db).await.unwrap();
    if devices.len()>0{
        let output = ResponseData{message:"successfully listed devices".to_string(),status:true,data:devices};
        HttpResponse::Ok().json(output)
    }else{
        let output = Response{message:"unable to list devices".to_string(),status:false};
        HttpResponse::Ok().json(output)
    }
 
}


#[post("/device/log")]
pub async fn log_device(state:Data<AppState>,body:Json<CreateDevice>) -> impl Responder {
    let hashedpassword = hash(body.password.to_string(), DEFAULT_COST).unwrap();
    let secret = hash(body.password.to_string(), DEFAULT_COST).unwrap();
    debug!("{}",hashedpassword);
    match sqlx::query_as::<_,Device>("INSERT INTO device(username,password,secret,status,isemailverified,isphoneverified) VALUES($1,$2,$3,$4,$5,$6) returning id,username,password,secret,status,isemailverified,isphoneverified")
    .bind(body.username.to_string())
    .bind(hashedpassword.to_string())
    .bind(secret.to_string())
    .bind(body.status)
    .bind(body.isemailverified)
    .bind(body.isphoneverified)
    .fetch_one(&state.db)
    .await
    {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(_) => HttpResponse::NotFound().json("No administrators found"),

    }
 
}