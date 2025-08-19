use static_files::resource_dir;
use embed_resource;
//use std::env::consts::OS;
//-> std::io::Result<()>
fn main()  {
    //println!("Current OS: {}", std::env::consts::OS);
    
    let _ = resource_dir("../activation-ui/dist").build();
    embed_resource::compile("icons.rc")
    
}