# rustyparty

A real-time party game platform built in Rust. Friends join a room from their phones with a 4-letter code, vote on a game, and play together live.

**Play it: [rustyparty.onrender.com](https://rustyparty.onrender.com/)**. It runs on a free server that sleeps when nobody is playing, so the first visit can take about a minute to wake it up.

<p>
  <img src="docs/screenshots/lobby.webp" width="160" alt="The lobby: the room code, a QR code, the points to win and four players" />
  <img src="docs/screenshots/deck-vote.webp" width="160" alt="Everyone votes on the deck: Starter or Spicy" />
  <img src="docs/screenshots/play.webp" width="160" alt="A player picks an answer card, which fills the blank in the prompt" />
  <img src="docs/screenshots/judging.webp" width="160" alt="The judge picks the best answer without knowing who played it" />
  <img src="docs/screenshots/winner.webp" width="160" alt="The round's winner and the scores" />
</p>

## How it works

- **No app store, no account.** Everyone plays in their phone's browser, and it can be added to the home screen like an app. One player creates a room and gets a code like `KXTP`.
- **Easy to join.** Friends type the code on a phone-style keyboard, scan the QR code, or open a shared link, then pick a nickname and an avatar. The code and a big QR code are one tap away during a game too, so people can join mid-game.
- **Vote on the game, then the deck.** When everyone is ready, the room votes on the game, then on its deck. Votes show up live, and a tie is broken at random.
- **Drop-in friendly.** If a phone locks or the connection drops, that player gets their seat, cards and score back. Players who arrive late are dealt in at the next round.
- **Nobody holds up the game.** The game doesn't wait for players whose phones are down. Someone who misses two rounds in a row sits out until they play again. If the judge drops, the round goes to the next judge. If the host is away for 30 seconds, another player becomes host.
- **Play again.** After a game the final scores are shown and the room goes back to the lobby, so the same group can play another round. The lobby keeps count of how many games each player has won.
- **Works on a laptop too.** On a bigger screen the game spreads into two columns, and keyboard shortcuts pick cards, vote and judge.

## Bad Takes

The first game is **Bad Takes**, an adult fill-in-the-blank card game for 3 to 10 players.

Each round one player is the judge and reveals a prompt with a blank. Everyone else picks the funniest answer card from their hand, sees it in the sentence, and plays it into a bag. The judge pulls the answers out one at a time and reads them aloud without knowing who played what, then gives the point to a favourite. While the answers are read, everyone else can send quick reactions that pop up on every phone. The judge role moves round the table, and the first to reach the target score wins.

There are three decks: **Starter**, cheeky and rude; **Family**, silly but fine for kids and grandparents; and **Spicy**, filthier and darker.

## Architecture

```mermaid
flowchart LR
    P1["Phone<br/>(React app)"] <-->|WebSocket| S["Rust server<br/>(Axum)"]
    P2["Phone"] <-->|WebSocket| S
    P3["Phone"] -->|"create or find a room<br/>(HTTP)"| S
    S --> R1["Room KXTP<br/>(its own Tokio task)"]
    S --> R2["Room PERJ<br/>(its own Tokio task)"]
    R1 --> G["Game rules<br/>(Bad Takes)"]
```

- **Each room runs on its own.** Every room is a separate Tokio task that owns its players, vote and game, and handles one message at a time from a queue. Rooms never share state, so there are no locks around a game and no two messages can change the same game at once.
- **Games are plain rules.** A game gets players' moves and timer events, and answers by writing out messages and timers to start. It never touches the network or the clock, so every rule is tested without a server.
- **The server is the referee.** Phones send what a player wants to do, and the server checks it before anything changes. Each player gets their own view of the game, so a hand of cards only ever goes to the phone it belongs to. A test checks that.
- **Built for real phones.** Players reconnect with a saved token, and each player has a grace period before their seat is given up. Timers live on the server, so a phone that sleeps can't stop a round.
- **Safe to put online.** The server limits how fast rooms can be created and messages sent, only accepts connections from its own site, and sends strict security headers.
- **One small deployment.** The frontend is built into the same Docker image as the server, which serves both the pages and the WebSockets.

## Built to grow

Every game is a separate module on the shared engine. Rooms, voting, reconnecting and timers work the same for every game, and a game can offer several decks. New games can be added without changing the rest. Ideas for later include a drawing game, trivia, custom decks, and a shared screen mode where a TV shows the game and phones become controllers.

## Tech

- **Backend:** Rust, Axum, Tokio
- **Frontend:** React, TypeScript, Vite
- **Hosting:** Docker on Render