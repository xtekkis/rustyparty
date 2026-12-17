// Dead Man's Hand: no-limit Texas Hold'em with play chips, where going broke isn't the end
// Which hand wins
pub mod evaluator;
// What a player has, and what one more shared card could give them
pub mod hint;

#[cfg(test)]
mod tests;
