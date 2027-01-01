//! test/healt_check.rs

use reqwest::Client;
use std::net::TcpListener;



#[tokio::test]
async fn health_check_works(){
    //Arrange (Preparar)
    //spawn_app levanta nuestra app en segundo plano para poder mandarle request 
    //sin quedarse colgado
    let address = spawn_app();

    //reqwest realiza solicitudes HTTP contra nuestra aplicacion, aqui se levanta
    //se crea un cliente HTTP
    let client = reqwest::Client::new();

    //Act
    let response = client
        .get(&format!("{}/health_check", &address))
        .send()
        .await
        //viene del Option, si da error devuelve el mensaje.
        .expect("failed to execute request.");

    //Assert
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());

}


    //lanza la aplicacion en segundo plano de alguna manera
fn spawn_app() -> String {
   let listener = TcpListener::bind("127.0.0.1:0")
    .expect("Failed to bind random port");

    let port = listener.local_addr().unwrap().port();
    let server = mail_engine::run(listener).expect("Failed to bind address");

    // Lanza el servidor como una tarea en segundo plano
    // tokio::spawn devuelve un handle al future lanzado,
    // pero aquí no lo usamos, de ahí el let sin asignación
    let _ = tokio::spawn(server);

    format!("http://127.0.0.1:{}", port)
    }

