# rust-service

Servizio REST minimale in Rust e Rocket. Espone una lista di utenti mantenuta in memoria durante l'esecuzione del processo.

## Requisiti e avvio

Installa Rust tramite <https://rustup.rs>, poi dalla cartella del repository:

```bash
cd rust-service
cargo run
```

Il server Rocket ascolta normalmente su <http://localhost:8000>. In un altro terminale puoi eseguire i test con `cargo test`.

## Tutorial API

Controlla la lista (inizialmente vuota):

```bash
curl http://localhost:8000/users
```

Aggiungi un utente inviando JSON con un ID numerico e un nome:

```bash
curl -X POST http://localhost:8000/users \\
  -H 'Content-Type: application/json' \\
  -d '{"id":1,"name":"Ada Lovelace"}'
```

Richiama `GET /users` per vedere l'utente. Un nome vuoto o un ID già presente non viene aggiunto; la risposta indica il problema. Non ci sono endpoint di modifica o cancellazione.

## Limiti

Gli utenti sono conservati solo in RAM: riavviare il server cancella la lista. Il servizio non ha autenticazione né database; usalo per prove locali, non per dati personali o in produzione.
