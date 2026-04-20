#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    Env, String, Address
};

// Struktur Task
#[contracttype]
#[derive(Clone)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub completed: bool,
}

// Key untuk storage (user + task id)
#[contracttype]
pub struct TaskKey {
    pub user: Address,
    pub id: u32,
}

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {

    // ➕ Tambah task (pakai wallet)
    pub fn add_task(env: Env, user: Address, id: u32, title: String) {
        // 🔐 Validasi wallet (harus sign transaksi)
        user.require_auth();

        let key = TaskKey { user: user.clone(), id };

        let task = Task {
            id,
            title,
            completed: false,
        };

        env.storage().instance().set(&key, &task);
    }

    // 📄 Ambil task
    pub fn get_task(env: Env, user: Address, id: u32) -> Task {
        let key = TaskKey { user, id };

        env.storage()
            .instance()
            .get(&key)
            .unwrap()
    }

    // ✔️ Selesaikan task
    pub fn complete_task(env: Env, user: Address, id: u32) {
        user.require_auth();

        let key = TaskKey { user: user.clone(), id };

        let mut task: Task = env.storage()
            .instance()
            .get(&key)
            .unwrap();

        task.completed = true;

        env.storage().instance().set(&key, &task);
    }

    // ❌ Hapus task
    pub fn delete_task(env: Env, user: Address, id: u32) {
        user.require_auth();

        let key = TaskKey { user, id };

        env.storage().instance().remove(&key);
    }
}