use actix_web::{
    get,post,  
    web::{Data,Json,Path},
    Responder, HttpResponse
};
use crate::AppState;
use serde::{Deserialize,Serialize};


pub fn initial_setup(state:Data<AppState>,body:Json<AuthAdmin>) -> impl Responder{

}