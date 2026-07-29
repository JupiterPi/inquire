use std::collections::{HashMap, HashSet};

use inquire::{Autocomplete, Text};

fn main() {
    let made_up_usernames = [
        "alice", "bob", "charlie", "dave", "eve", "frank", "grace", "heidi", "ivan", "judy",
    ];
    let made_up_username_delay = std::time::Duration::from_secs(1);

    let input = Text::new("Enter a made-up username:")
        .with_autocomplete(MadeUpUsernameCompleter {
            made_up_usernames_source: made_up_usernames.iter().map(|s| s.to_string()).collect(),
            made_up_username_delay,
            request_start_for_input: HashMap::new(),
            fetched_made_up_usernames: Vec::new(),
            fetched_inputs: HashSet::new(),
        })
        .prompt();
    match input {
        Ok(username) => println!("You entered: {}", username),
        Err(err) => eprintln!("Error: {:?}", err),
    }
}

#[derive(Clone)]
struct MadeUpUsernameCompleter {
    made_up_usernames_source: Vec<String>,
    made_up_username_delay: std::time::Duration,
    request_start_for_input: HashMap<String, Option<std::time::Instant>>,
    fetched_made_up_usernames: Vec<String>,
    fetched_inputs: HashSet<String>,
}

impl Autocomplete for MadeUpUsernameCompleter {
    fn get_suggestions(&mut self, input: &str) -> Result<Vec<String>, inquire::CustomUserError> {
        if input.is_empty() {
            return Ok(vec![]);
        }

        if !self.request_start_for_input.contains_key(input) && !self.fetched_inputs.contains(input)
        {
            self.request_start_for_input
                .insert(input.to_string(), Some(std::time::Instant::now()));
        }

        Ok(self
            .fetched_made_up_usernames
            .iter()
            .filter(|username| username.starts_with(input))
            .cloned()
            .collect::<Vec<String>>())
    }

    fn updated_suggestions_available(&mut self, input: &str) -> bool {
        // write to file
        std::fs::write(
            "autocomplete_log.txt",
            format!(
                "Checking at instant: {:?}, input: {}, request_start: {:?}\n",
                std::time::Instant::now(),
                input,
                self.request_start_for_input.get(input)
            ),
        )
        .unwrap();

        // fake delay to simulate fetching suggestions from a remote source
        if let Some(Some(request_start)) = self.request_start_for_input.get(input) {
            if request_start.elapsed() >= self.made_up_username_delay {
                for username in &self.made_up_usernames_source {
                    if username.starts_with(input) {
                        self.fetched_made_up_usernames.push(username.clone());
                    }
                }
                self.request_start_for_input.insert(input.to_string(), None);
                self.fetched_inputs.insert(input.to_string());
                return true;
            }
        }
        false
    }

    fn get_completion(
        &mut self,
        _input: &str,
        highlighted_suggestion: Option<String>,
    ) -> Result<inquire::autocompletion::Replacement, inquire::CustomUserError> {
        Ok(highlighted_suggestion)
    }
}
