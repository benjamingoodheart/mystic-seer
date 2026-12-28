use rand::random_range;
use std::error::Error;
use colored::{ Colorize };
use inquire::{ Text, Confirm, validator::{Validation } };
//TODO: LOOK INTO STRING VALIDATOR TO SOLVE WEIRD BEHAVIOR
pub struct MysticSeer<'a> {
    pub answers: Vec<&'a str>,
}

impl<'a> MysticSeer<'a> {
    pub fn new() -> MysticSeer<'a> {
        MysticSeer {
            answers: vec![
                "Why not?",
                "It is quite possible.",
                "You may never know.",
                "If you move soon.",
                "That makes a good deal of sense.",
                "Try again.",
                "There's no question about it.",
                "Do you dare risk finding out?",
                "What do you think?",
                "Your chances are good.",
                "It has already been taken care of.",
                "If that's what you really want.",
                "The answer to that is obvious.",
                "That's up to you to find out.",
                "It all depends on your point of view."
            ],
        }
    }

    pub fn prompt(&self) -> Result<(), &str> {
        let first_prompt = Confirm::new("Would you like to put a penny into the Mystic Seer?")
            .with_help_message("Press the escape key to exit.")
            .prompt();

        match first_prompt {
            Ok(true) => {
                let _: Result<_, &str> = self.ask_seer();
                Ok(())
            }
            Ok(false) => {
                Ok(println!("{}", "You selected no...just in the nick of time.".green().italic()))
            }
            Err(err) => { Ok(println!("Goodbye!")) }
        }
    }
    pub fn ask_seer(&self) -> Result<(), &str> {
        let validator = |input: &str| (
            if self.validate_yes_no_question(input.as_ref()) != Ok(true) {
                Ok(
                    Validation::Invalid(
                        "Please only ask a yes or no question...Try starting it with
            -> Am
            -> Could
            -> Can 
            -> Will
            -> Does
            -> Do
            -> Is
            -> May"
                            .dimmed()
                            .into()
                    )
                )
            } else {
                Ok(Validation::Valid)
            }
        );

        let question = Text::new("Ask the seer a yes or no question....")
            .with_validator(validator)
            .with_help_message("Press the escape key to exit.")
            .prompt();

        match question {
            Ok(question) => {
                let ans = self.get_random_answer();
                println!("{}", ans);
                Ok(self.ask_seer()?)
            }

            Err(err) => Ok(println!("Error while asking the seer: {}", err)),
        }
    }

    pub fn get_answer_length(&self) -> usize {
        self.answers.len()
    }

    pub fn get_random_answer(&self) -> String {
        let ind = random_range(0..self.answers.len());
        self.answers[ind].to_string()
    }

    fn validate_yes_no_question(&self, question: &str ) -> Result<bool, &str> {
        if question.ends_with("?") {
            match question {
                _ if
                    question.to_uppercase().trim().starts_with("AM") |
                    question.to_uppercase().trim().starts_with("COULD") |
                    question.to_uppercase().trim().starts_with("CAN") |
                    question.to_uppercase().trim().starts_with("DOES") |
                    question.to_uppercase().trim().starts_with("WILL") |
                    question.to_uppercase().trim().starts_with("IS") |
                    question.to_uppercase().trim().starts_with("DO") |
                    question.to_uppercase().trim().starts_with("MAY")
                => {
                    Ok(true)
                }
                &_ => { Ok(false) }
            }
        } else {
            Err("Ah!")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MysticSeer;
    #[test]
    fn basics() {
        let seer = MysticSeer::new();
        assert_eq!(seer.answers.len(), 15);

        assert_eq!(
            seer.answers.iter().any(|&answer| answer.contains("Your chances are good")),
            true
        );
        assert_eq!(
            seer.answers.iter().any(|&answer| answer.contains("Come again real soon")),
            false
        );
    }

    #[test]
    fn random_answers() {
        let seer = MysticSeer::new();

        let mut rand_answer = seer.get_random_answer();
        assert_eq!(
            seer.answers.iter().any(|&answer| answer == rand_answer),
            true
        );

        rand_answer = "I am just a napkin dispenser.".to_string();
        assert_eq!(
            seer.answers.iter().any(|&answer| answer == rand_answer),
            false
        );
    }

    #[test]
    fn validation() {
        let seer = MysticSeer::new();

        let mut question = " Can I become a mystic seer?";
        assert_eq!(seer.validate_yes_no_question(question), true);

        question = "Does she love me?";
        assert_eq!(seer.validate_yes_no_question(question), true);

        question = "What's the future looking like?";
        assert_eq!(seer.validate_yes_no_question(question), false);

        question = "Do I have the illest style of them all";
        assert_eq!(seer.validate_yes_no_question(question), false);

        question = "ANSWER ME YOU DEVIL";
        assert_eq!(seer.validate_yes_no_question(question), false);
    }
}
