
pub struct Storage {
  pub data: std::collections::HashMap<String, String>,
}

impl Storage {
  pub fn new() -> Self {
    Self {
      data: std::collections::HashMap::new(),
    }
  }

  pub fn set(&mut self, key: &str, value: &str) -> bool {
    self.data.insert(key.to_string(), value.to_string());
    true
  }

  pub fn get(&self, key: &str) -> Option<&String> {
    self.data.get(key)
  }

  pub fn delete(&mut self, key: &str) -> Result<String, &'static str> {
    match self.data.remove(key) {
      Some(val) => Ok(val),
      None => Err("That key does not exist"),
    }
  }

  pub fn exist(&self, key: &str) -> Option<bool> {
    let res = self.data.get(key);

    match res {
      Some(_) => Some(true),
      None => None,
    }
  }

  pub fn keys(&self) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();

    for key in self.data.keys() {
      res.push(key.clone());
    }

    res
  }

  pub fn clear(&mut self) {
    self.data.clear();
  }

  pub fn increment(&mut self, key: &str) -> Result<i32, &'static str> {
    let value = self.data.get(key);

    match value {
      Some(val) => {
        let int_val = val.parse::<i32>();

        match int_val {
          Ok(mut int) => {
            int += 1;

            self.delete(key)?;
            self.set(key, &int.to_string());

            Ok(int)
          }
          Err(_) => {
            Err("we can parse only integers")
          }
        }
      }
      None => {
        Err("That key does not exist")
      }
    }
  }
}
