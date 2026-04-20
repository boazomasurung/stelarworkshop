# Soroban To-Do List Smart Contract with Wallet Integration

## 📌 Description

This project is a decentralized To-Do List application built using **Soroban Smart Contracts** on the **Stellar blockchain**.

Unlike the basic "Hello World" example, this application implements a **multi-user system with wallet-based authentication**, where each user is identified by their blockchain wallet address.

The application demonstrates how Web3 concepts such as **decentralized identity, transaction authorization, and on-chain storage** can be applied in a real use case.

---

## 💳 Wallet Integration

This application uses a Web3 approach where:

* Users are identified using their wallet address
* No traditional login system is required
* All interactions must be authorized using wallet signatures
* Each user can only access their own tasks

Compatible wallet:

* Freighter Wallet (Stellar browser extension)

---

## 🚀 Features

* ➕ Add new tasks (wallet authenticated)
* 📄 Retrieve task by ID
* ✔️ Mark task as completed
* ❌ Delete task
* 🔐 Wallet-based authentication (`require_auth`)
* 👥 Multi-user support (each wallet has its own tasks)
* 💾 On-chain data storage

---

## 🧱 Smart Contract Details

* **Contract Name:** `TodoContract`
* **Language:** Rust (`#![no_std]`)
* **Framework:** Soroban SDK
* **Blockchain:** Stellar (Soroban)
* **Authentication:** Wallet Address

---

## ⚙️ How It Works

1. User connects their wallet
2. Wallet provides a public address
3. User interacts with the smart contract
4. Each transaction must be signed
5. Tasks are stored using `(user address + task ID)` as key

---

## 🔧 Functions Overview

### Add Task

Creates a new task for a specific wallet user.

### Get Task

Retrieves task data based on user and task ID.

### Complete Task

Marks a task as completed (requires wallet authorization).

### Delete Task

Removes a task from storage (requires wallet authorization).

---

## 📂 Project Structure

```id="7u2h4o"
.
├── contracts
│   └── hello-world
│       ├── src
│       │   ├── lib.rs        # Smart contract logic
│       │   └── test.rs       # Unit testing
│       └── Cargo.toml
├── Cargo.toml
└── README.md
```

---

## 🌐 Testnet Deployment

* **Network:** Stellar Soroban Testnet
* **Smart Contract ID:**

```id="p0n3kx"
PASTE_YOUR_CONTRACT_ID_HERE
```

> Replace this with your actual deployed contract ID.

---

## 🖥️ Testnet Interaction Screenshot

```id="x2p1ra"
[INSERT SCREENSHOT OF DEPLOY / FUNCTION CALL HERE]
```

Include screenshots of:

* Contract deployment
* Function execution (add_task, get_task)
* Output result

---

## 🛠️ How to Run

### 1. Build Contract

```bash id="o5h2kb"
cargo build --target wasm32-unknown-unknown --release
```

### 2. Run Tests

```bash id="y1g9rm"
cargo test
```

### 3. Deploy to Testnet

```bash id="7rmc9n"
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/hello_world.wasm \
  --network testnet
```

---

## 💡 Future Improvements

* Display all tasks (list feature)
* Add deadline and priority
* Build frontend (Flutter / React)
* Integrate fully with Freighter Wallet
* Improve UI/UX for Web3 interaction

---

## 👨‍💻 Author

* Name: *[Your Name]*
* Project: Soroban Smart Contract Assignment

---

## 📜 License

This project is created for educational purposes.
