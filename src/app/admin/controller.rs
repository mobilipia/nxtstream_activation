use actix_web::{
    get,post,  
    web::{Data,Json,Path},
    Responder, HttpResponse
};
use crate::app::admin::model::{AuthAdmin,CreateAdmin,Admin,get_admin,Response,ResponseData,get_all_admins};
use crate::AppState;
use bcrypt::{DEFAULT_COST, hash, verify}; 

#[post("/admin/auth")]
pub async fn admin_auth(state:Data<AppState>,body:Json<AuthAdmin>) -> impl Responder {
    let result =  get_admin(&state.db,&body.username.to_string()).await;
    match result{
        Ok(admin) =>{
            println!("{}",body.password.to_string());
            println!("{}",admin.password);
            let status= verify(body.password.to_string(),&admin.password).unwrap();
            //println!("{}",status);
            if status{
                let mut admins = Vec::new();
                admins.push(admin);
                let output = ResponseData{message:"successfully logged in".to_string(),status:true,data:admins};
                HttpResponse::Ok().json(output)
            }else{
                let output = Response{message:"invalid username/password".to_string(),status:false};
                HttpResponse::Ok().json(output)
            }
        }
        Err(_) => {
            let output = Response{message:"invalid username/password".to_string(),status:false};
            HttpResponse::Ok().json(output)
        },
    }
    
 
}

#[get("/admin/list")]
pub async fn list_admin(state:Data<AppState>) -> impl Responder {
    let admins =  get_all_admins(&state.db).await.unwrap();
    if admins.len()>0{
        let output = ResponseData{message:"successfully listed administrators".to_string(),status:true,data:admins};
        HttpResponse::Ok().json(output)
    }else{
        let output = Response{message:"unable to list administrators".to_string(),status:false};
        HttpResponse::Ok().json(output)
    }
 
}


#[post("/admin/create")]
pub async fn create_admin(state:Data<AppState>,body:Json<CreateAdmin>) -> impl Responder {
    let hashedpassword = hash(body.password.to_string(), DEFAULT_COST).unwrap();
    let secret = hash(body.password.to_string(), DEFAULT_COST).unwrap();
    match sqlx::query_as::<_,Admin>("INSERT INTO admin(username,password,secret,status,isemailverified,isphoneverified) VALUES($1,$2,$3,$4,$5,$6) returning id,username,password,secret,status,isemailverified,isphoneverified")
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


#[post("/admin/update")]
pub async fn update_admin(state:Data<AppState>) -> impl Responder {
   
    match sqlx::query_as::<_,Admin>("SELECT id,username,password,secret,isemailverified,isphoneverified,status FROM admin")
    .fetch_all(&state.db)
    .await
    {
        Ok(admins) => HttpResponse::Ok().json(admins),
        Err(_)  => HttpResponse::NotFound().json("No administrators found"),

    }
 
}


#[get("/admin/delete/{id}")]
pub async fn delete_admin(state:Data<AppState>,path: Path<i32>) -> impl Responder {
   let id:i32 = path.into_inner();
    match sqlx::query_as::<_,Admin>("DELETE FROM admin WHERE id=$1")
    .bind(id)
    .fetch_one(&state.db)
    .await
    {
        Ok(admin)  => HttpResponse::Ok().json(admin),
        Err(_)  => HttpResponse::NotFound().json("No admins found"),

    }
 
}


#[get("/admin/gen3")]
pub async fn gen3(state:Data<AppState>) -> impl Responder {
    let hashedpassword = hash("admin".to_string(), DEFAULT_COST).unwrap();
    let secret = hash("admin".to_string(), DEFAULT_COST).unwrap();
    match sqlx::query_as::<_,Admin>("INSERT INTO admin(username,password,secret,status,isemailverified,isphoneverified) VALUES($1,$2,$3,$4,$5,$6) returning id,username,password,secret,status,isemailverified,isphoneverified")
    .bind("admin".to_string())
    .bind(hashedpassword.to_string())
    .bind(secret.to_string())
    .bind(1)
    .bind(1)
    .bind(1)
    .fetch_one(&state.db)
    .await
    {
        Ok(user) => HttpResponse::Ok().json(user),
        Err(_) => HttpResponse::NotFound().json("No administrators found"),

    }
 
 
}
