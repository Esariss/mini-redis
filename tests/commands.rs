#[cfg(test)]
mod tests{
  use mini_redis::commands::*;
  use mini_redis::storage::Storage;

  #[test]
  fn test_run(){
    let commands = "SET name boka\n\nEXIST name\n\n\n\n\n\n EXIST name\n";
    let mut storage = Storage::new();
    let mini_redis = Commands::run(commands, &mut storage);
    let expected_res: Vec<Response> = vec![Response::Success(),  Response::Success(), Response::Success()];
    assert_eq!(mini_redis, Ok(expected_res));
  }

  #[test]
  fn test_set() {
    let mut storage = Storage::new();

    let result = Commands::run("SET name Boka", &mut storage);

    assert_eq!(result, Ok(vec![Response::Success()]));
  }

  #[test]
  fn test_get() {
    let mut storage = Storage::new();
    storage.set("name", "Boka");

    let result = Commands::run("GET name", &mut storage);

    assert_eq!(result, Ok(vec![Response::Value("Boka".to_string())]));
  }

  #[test]
  fn test_get_nonexistent() {
    let mut storage = Storage::new();

    let result = Commands::run("GET unknown", &mut storage);

    assert_eq!(result, Ok(vec![Response::None]));
  }

  #[test]
  fn test_delete() {
    let mut storage = Storage::new();
    storage.set("name", "Boka");

    let result = Commands::run("DELETE name", &mut storage);

    assert_eq!(result, Ok(vec![Response::Success()]));
    assert_eq!(storage.get("name"), None);
  }

  #[test]
  fn test_exist() {
    let mut storage = Storage::new();
    storage.set("name", "Boka");

    let result = Commands::run("EXIST name", &mut storage);

    assert_eq!(result, Ok(vec![Response::Success()]));
  }

  #[test]
  fn test_exist_nonexistent() {
    let mut storage = Storage::new();

    let result = Commands::run("EXIST unknown", &mut storage);

    assert_eq!(result, Ok(vec![Response::None]));
  }

  #[test]
  fn test_keys() {
    let mut storage = Storage::new();
    storage.set("name", "Boka");
    storage.set("age", "17");

    let result = Commands::run("KEYS", &mut storage).unwrap();

    match &result[0] {
      Response::Keys(keys) => {
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"name".to_string()));
        assert!(keys.contains(&"age".to_string()));
      }
      _ => panic!("Expected Response::Keys"),
    }
  }

  #[test]
  fn test_clear() {
    let mut storage = Storage::new();
    storage.set("name", "Boka");
    storage.set("age", "17");

    let result = Commands::run("CLEAR", &mut storage);

    assert_eq!(result, Ok(vec![Response::Success()]));
    assert!(storage.keys().is_empty());
  }

  #[test]
  fn test_increment() {
    let mut storage = Storage::new();
    storage.set("counter", "10");

    let result = Commands::run("INCREMENT counter", &mut storage);

    assert_eq!(result, Ok(vec![Response::Success()]));
    assert_eq!(storage.get("counter"), Some(&"11".to_string()));
  }

  #[test]
  fn test_multiple_commands() {
    let mut storage = Storage::new();

    let result = Commands::run(
      "SET name Boka\nGET name\nEXIST name",
      &mut storage,
    );

    assert_eq!(
      result,
      Ok(vec![
        Response::Success(),
        Response::Value("Boka".to_string()),
        Response::Success(),
      ])
    );
  }

  #[test]
  fn test_invalid_command() {
    let mut storage = Storage::new();

    let result = Commands::run("UNKNOWN name", &mut storage);

    assert!(result.is_err());
  }
}
