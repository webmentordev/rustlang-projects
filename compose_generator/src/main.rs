use anyhow::{Context, Result, bail};
use rand::seq::IndexedRandom;
use std::{env, io::Write, net::TcpListener};

#[derive(Debug)]
enum Platform {
    Mysql,
    Pgsql,
    Redis,
    PgsqlRedis,
    MySqlRedis,
}

impl Platform {
    fn from_arg(arg: &str) -> Option<Self> {
        match arg {
            "mysql" => Some(Platform::Mysql),
            "pgsql" => Some(Platform::Pgsql),
            "redis" => Some(Platform::Redis),
            "pgsql-redis" => Some(Platform::PgsqlRedis),
            "mysql-redis" => Some(Platform::MySqlRedis),
            _ => None,
        }
    }
}

const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn is_port_available(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_ok()
}

fn get_available_port(port: u16) -> Option<u16> {
    (port..=u16::MAX).find(|&p| is_port_available(p))
}

fn main() -> Result<()> {
    let Some(arg) = env::args().nth(1) else {
        bail!("Usage: <mysql|pgsql|redis|mysql-redis|pgsql-redis>");
    };

    let Some(platform) = Platform::from_arg(&arg) else {
        bail!("Invalid platform: {arg}");
    };

    generate_compose(platform)?;

    Ok(())
}

fn generate_compose(platform: Platform) -> Result<()> {
    let mut file = std::fs::File::create_new("./compose.yml")
        .context("compose.yml already exists or can't be created")?;
    let content = match platform {
        Platform::Mysql => get_mysql(),
        Platform::Pgsql => get_pgsql(),
        Platform::Redis => get_redis(),
        Platform::PgsqlRedis => format!("{}{}", get_pgsql(), get_redis()),
        Platform::MySqlRedis => format!("{}{}", get_mysql(), get_redis()),
    };
    let content = format!("services:{}", content);
    file.write_all(content.as_bytes())?;
    Ok(())
}

fn generate_password(length: usize) -> String {
    let mut rng = rand::rng();
    (0..length)
        .map(|_| *CHARSET.choose(&mut rng).expect("CHARSET is non-empty") as char)
        .collect()
}

fn get_pgsql() -> String {
    let port = get_available_port(5432)
        .context("No available port found for postgres")
        .unwrap();
    let password = generate_password(24);
    println!("==============");
    println!("Database: pg_db");
    println!("User: pg_user");
    println!("Password: {}", password);
    println!("IPAddr: 127.0.0.1:{}", port);
    println!("==============");
    format!(
        r#"
    pgdb_db:
        image: postgres:18
        restart: always
        environment:
            POSTGRES_DB: pg_db
            POSTGRES_USER: pg_user
            POSTGRES_PASSWORD: '{password}'
        ports:
            - 127.0.0.1:{port}:5432
        volumes:
            - ./db_pgdb:/var/lib/postgresql
"#
    )
}

fn get_redis() -> String {
    let port = get_available_port(6379)
        .context("No available port found for redis")
        .unwrap();
    let password = generate_password(15);
    println!("==============");
    println!("Redis server:");
    println!("Password: {}", password);
    println!("IPAddr: 127.0.0.1:{}", port);
    println!("==============");
    format!(
        r#"
    redis_db:
        image: redis:8
        restart: always
        command: ["redis-server", "--requirepass", "{password}", "--appendonly", "yes"]
        ports:
            - 127.0.0.1:{port}:6379
        volumes:
            - ./db_redis:/data
    "#,
    )
}

fn get_mysql() -> String {
    let port = get_available_port(3306)
        .context("No available port found for mysql")
        .unwrap();
    let password = generate_password(24);
    println!("==============");
    println!("Database: mysql_db");
    println!("User: mysql_user");
    println!("Password: {}", password);
    println!("IPAddr: 127.0.0.1:{}", port);
    println!("==============");
    format!(
        r#"
    mysql_db:
        image: mysql:8.4
        restart: always
        environment:
            MYSQL_DATABASE: mysql_db
            MYSQL_USER: mysql_user
            MYSQL_PASSWORD: '{password}'
            MYSQL_ROOT_PASSWORD: '{password}'
        ports:
            - 127.0.0.1:{port}:3306
        volumes:
            - ./db_mysql:/var/lib/mysql
    "#,
    )
}
