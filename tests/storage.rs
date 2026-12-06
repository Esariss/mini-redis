#[cfg(test)]
mod tests{
  use mini_redis::storage::*;

  #[test]
  fn is_create(){
    let storage = Storage::new();
    assert_eq!(storage.data.len(), 0);
  }

  #[test]
  fn is_set(){
    let mut storage = Storage::new();
    let res = storage.set("NAME", "!!!!!!!!!!");
    assert!(res);
  }

  #[test]
  fn is_get_some_val(){
    let mut storage = Storage::new();
    storage.set("NAME", "!!!!!!!!!!");
    assert_eq!(storage.get("NAME"), Some(&"!!!!!!!!!!".to_string()));
  }

  #[test]
  fn delete_by_key(){
    let mut storage = Storage::new();
    storage.set("NAME", "!!!!!!!!!!");
    let res  =storage.delete("NAME");

    assert_eq!(res, Ok("!!!!!!!!!!".to_string()));

    let res  =storage.delete("NAME");

    assert_eq!(res, Err("That key does not exist"));

  }

  #[test]
  fn does_exist(){
    let mut storage = Storage::new();
    storage.set("NAME", "!!!!!!!!!!!");
    let res  =storage.exist("NAME");
    assert_eq!(res, Some(true));
    storage.delete("NAME").unwrap();
    let res  =storage.exist("NAME");
    assert_eq!(res, None);
  }

  #[test]
  fn get_all_keys(){
    let mut storage = Storage::new();
    storage.set("NAME", "!!!!!!!!!!!");
    storage.set("KEY1", "!!!!!!!!!!");
    storage.set("KEY2", "!!!!!!!!!");
    let mut res = storage.keys();
    assert_eq!(res.sort(), vec!["NAME","KEY1", "KEY2"].sort());
  }

  #[test]
  fn clear(){
    let mut storage = Storage::new();
    storage.set("NAME", "!!!!!!!!!!!");
    storage.set("KEY1", "!!!!!!!!!");
    assert_eq!(storage.data.len(), 2);
    storage.clear();
    assert_eq!(storage.data.len(), 0);
  }
  
  #[test]
  fn increment(){
    let mut storage = Storage::new();
    storage.set("INT_VAL", "12");
    let res = storage.increment("INT_VAL");
    assert_eq!(res, Ok(13));
  }

  #[test]
  fn increment_err(){
    let mut storage = Storage::new();
    storage.set("INT_VAL", "12a");
    let res = storage.increment("INT_VAL");
    assert_eq!(res, Err("we can parse only integers"));
  }
}