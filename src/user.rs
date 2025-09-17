include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use std::{
    fs::File,
    io::{BufReader, Lines},
};

use crate::utils::read_lines;

#[derive(Debug)]
pub struct User {
    name: String,
    alg_type: AlgType,
    id: String,
    salt: String,
    params: String,
    hash: String,
}

#[derive(Debug)]
pub enum AlgType {
    Yescryp,
    GOSTYescryp,
    Scrypt,
    Bcrypt,
    SHA512Crypt,
    SHA256Crypt,
    SHA1Crypt,
    SunMD5,
    MD5Crypt,
    BSDICrypt,
    DESCrypt,
    BIGCrypt,
    NT,
    Undefined,
}

pub fn is_valid_user(line: String) -> bool {
    let pos = line.find(":");

    if pos.is_none() {
        println!("Invalid user line!!!");
        return false;
    }

    if line.chars().nth(pos.unwrap() + 1) == Some('$') {
        return true;
    } else {
        false
    }
}

pub fn count_users(lines: &mut Lines<BufReader<File>>) -> i32 {
    let mut n = 0;
    for line in lines.map_while(Result::ok) {
        if is_valid_user(line) {
            n += 1;
        }
    }
    n
}

pub fn parse_users(filepath: &str, users_amount: i32) -> Option<Vec<User>> {
    let mut users: Vec<User> = Vec::new();
    let mut cur_user = 0;
    if let Ok(lines) = read_lines(filepath) {
        for mut line in lines.map_while(Result::ok) {
            if cur_user > users_amount {
                println!(
                    "Incorrect users amount. Expected: {}, actual: {}",
                    users_amount, cur_user
                );
                return None;
            }

            let index: Option<usize> = line.find(":");
            if index.is_none() {
                continue;
            }
            let name = (&line[0..index.unwrap()]).to_string();

            line = line[index.unwrap() + 1..].to_string();

            if line.chars().nth(0) != Some('$') {
                continue;
            }

            let id_salt_hash_index = line.find(":");
            if id_salt_hash_index.is_none() {
                println!("User line may be corrupted");
                continue;
            }

            line = (&line[1..id_salt_hash_index.unwrap()]).to_string();
            let z: Vec<&str> = line.split("$").collect();

            let alg_type_str = z[0];

            let alg_type = match alg_type_str {
                "y" => AlgType::Yescryp,
                _ => AlgType::Undefined,
            };
            let user = match alg_type {
                AlgType::Yescryp | AlgType::GOSTYescryp => User {
                    name: name,
                    alg_type: alg_type,
                    id: z[0].to_string(),
                    params: ("$".to_string() + z[1]),
                    salt: z[2].to_string(),
                    hash: z[3].to_string(),
                },
                _ => User {
                    name: name,
                    alg_type: alg_type,
                    id: z[0].to_string(),
                    params: "".to_string(),
                    salt: z[1].to_string(),
                    hash: z[2].to_string(),
                },
            };
            users.push(user);
            cur_user += 1;
        }
        if cur_user < users_amount {
            println!(
                "Incorrect users amount. Expected: {}, actual: {}",
                users_amount, cur_user
            );
            return None;
        }
    }
    Some(users)
}

pub fn get_users() -> Option<Vec<User>> {
    if let Ok(mut lines) = read_lines("/etc/shadow") {
        let n = count_users(&mut lines);

        if n == 0 {
            println!("No valid user in system");
            return None;
        }

        println!("Found {} users", n);

        if let Some(users) = parse_users("/etc/shadow", n) {
            return Some(users);
        } else {
            return None;
        }
    } else {
        println!("Failed to open /etc/shadow/");
        return None;
    }
}

pub fn check_for_user_hash(users: &Vec<User>, line: String) -> bool {
    
    for user in users{
        unsafe{
            let id_param_salt = &(format!("${}{}${}", user.id, user.params, user.salt));
            let c_password = std::ffi::CString::new(line.clone()).expect("CString conversion failed");
            let c_salt = std::ffi::CString::new(id_param_salt.to_string()).expect("CString conversion failed");
            let hashed_password_ptr = rust_crypt(c_password.as_ptr(), c_salt.as_ptr()) ;
            if !hashed_password_ptr.is_null() {
                let hashed_password = std::ffi::CStr::from_ptr(hashed_password_ptr)
                    .to_string_lossy()
                    .into_owned();
                if hashed_password.contains(&user.hash){
                    println!("[+] {}:{}", user.name, line);
                }
            }
            else{
                println!("[!!!]Crypt failed string: {}, salt: {}", line, id_param_salt);
                continue;
            }
        } 
    }

    false
}

