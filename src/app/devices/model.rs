use serde::{Deserialize,Serialize};
use sqlx::{self,FromRow};
use sqlx::postgres::PgPool;
use std::any::{Any, TypeId};

/**
const STRING_DEFAULT:&str = "";
const INT_DEFAULT:i32 =0;
fn string_default() ->String{
    return STRING_DEFAULT.to_string()
}

fn int_default() ->i32{
    return INT_DEFAULT
}
*/
#[derive(Serialize,FromRow)]
pub struct Device{
    pub id:i32,
    pub username:String,
    pub password:String,
    pub secret:String,
    pub status:i32,
    pub isemailverified:i32,
    pub isphoneverified:i32
}

#[derive(Serialize,Deserialize)]
pub struct CreateDevice{
    pub username: String,
    pub password: String,
    pub secret: String,
    pub email: String,
    pub phone: String,
    pub firstname: String,
    pub lastname: String,
    pub status: i32,
    pub isemailverified:i32,
    pub isphoneverified:i32
}


#[derive(Serialize)]
pub struct Response{
    pub message:String,
    pub status:bool
}

#[derive(Serialize)]
pub struct ResponseData{
    pub message:String,
    pub status:bool,
    pub data:Vec<Device>
}


pub async fn get_all_devices(pool:&PgPool)->anyhow::Result<Vec<Device>>{

    let devices = sqlx::query_as::<_,Device>("SELECT id,username,password,secret,isemailverified,isphoneverified,status FROM device")
    .fetch_all(pool)
    .await?;

    Ok(devices)
}

pub async fn get_device(pool:&PgPool,deviceid:&str)->anyhow::Result<Device>{
    let device = sqlx::query_as::<_,Device>("SELECT * FROM device WHERE deviceid=$1").bind(deviceid)
    .fetch_one(pool)
    .await?;
    Ok(device) 
}
