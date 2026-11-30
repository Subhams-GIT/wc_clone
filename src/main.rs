use std::env;
use std::fs;


/*
 * l --> count how many lines are there in text
 * w  --> count words
 * c  --> total size of file , handles emojis and normal words 
 * m  --> character counting including emojis and non english characters
 * L  --> find the length of logest line in the text
 * */




fn check_total_lines(filename:String) -> i32{
    let mut total:i32=0;
    let contents=fs::read(filename).expect("cannot read file");
    // println!("{:?}",contents);
    for i in 0..contents.len(){
        if contents[i]==10 {
            total+=1;
        }
    }
    total
}

fn main() {
    let args:Vec<String>= env::args().collect();
    let query=&args[1].to_string();
    let filename=&args[2].to_string();
    // let doesexist=check_file(filename.to_string());
    // match doesexist{
    //     Some(exists)=> ,
    //     None => 
    // }

    match query.as_str(){
        "-l"=>println!("{:?}",check_total_lines(filename.to_string())),
        _=>println!("unknown command")
    }
}
