#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, String, Vec
};

// Enum untuk Storage Key agar lebih rapi dan dinamis
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Members,       // Menyimpan Vec<Address> (Daftar 3 anggota)
    Token,         // Menyimpan Address token yang digunakan (misal XLM/USDC)
    ProposalCount, // Menyimpan total proposal penarikan
    Proposal(u64), // Menyimpan detail proposal berdasarkan ID
}

// Struktur data untuk setiap pengajuan penarikan dana
#[contracttype]
#[derive(Clone, Debug)]
pub struct Proposal {
    pub id: u64,
    pub proposer: Address,       // Pembuat pengajuan
    pub recipient: Address,      // Penerima dana
    pub amount: i128,            // Jumlah dana
    pub description: String,     // Keperluan (misal: "Beli tenda RT")
    pub approvers: Vec<Address>, // Daftar anggota yang sudah setuju
    pub is_executed: bool,       // Status apakah dana sudah cair
}

#[contract]
pub struct UangKasContract;

#[contractimpl]
impl UangKasContract {
    
    // 1. Inisialisasi Kontrak (Daftarkan 3 Anggota & Token)
    pub fn init(env: Env, members: Vec<Address>, token: Address) {
        // Wajib 3 anggota sesuai kesepakatan
        if members.len() != 3 {
            panic!("Harus ada tepat 3 anggota yang didaftarkan!");
        }
        
        env.storage().instance().set(&DataKey::Members, &members);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::ProposalCount, &0u64);
    }

    // 2. Setor Uang Kas (Siapapun / Anggota bisa menyetor)
    pub fn deposit(env: Env, from: Address, amount: i128) {
        from.require_auth(); // Meminta otorisasi dari pengirim
        
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = token::Client::new(&env, &token_addr);
        
        // Pindahkan dana dari pengirim ke alamat kontrak uang kas ini
        token_client.transfer(&from, &env.current_contract_address(), &amount);
    }

    // 3. Buat Pengajuan Penarikan (Butuh uang untuk sesuatu)
    pub fn propose_withdrawal(
        env: Env, 
        caller: Address, 
        recipient: Address, 
        amount: i128, 
        description: String
    ) -> u64 {
        caller.require_auth();
        Self::verify_member(&env, &caller); // Cek apakah dia anggota sah

        // Hitung ID proposal baru
        let mut count: u64 = env.storage().instance().get(&DataKey::ProposalCount).unwrap_or(0);
        count += 1;

        // Otomatis masukkan pembuat ke daftar penyetuju pertama
        let mut approvers = Vec::new(&env);
        approvers.push_back(caller.clone()); 

        let proposal = Proposal {
            id: count,
            proposer: caller,
            recipient,
            amount,
            description,
            approvers,
            is_executed: false,
        };

        // Simpan data pengajuan ke storage
        env.storage().instance().set(&DataKey::Proposal(count), &proposal);
        env.storage().instance().set(&DataKey::ProposalCount, &count);

        count // Kembalikan ID proposal
    }

    // 4. Setujui Pengajuan (Persetujuan ke-2 akan otomatis mencairkan dana)
    pub fn approve(env: Env, caller: Address, proposal_id: u64) -> String {
        caller.require_auth();
        Self::verify_member(&env, &caller);

        let mut proposal: Proposal = env.storage().instance().get(&DataKey::Proposal(proposal_id))
            .expect("Proposal tidak ditemukan");

        if proposal.is_executed {
            panic!("Proposal ini sudah dieksekusi dan dana sudah cair");
        }

        if proposal.approvers.contains(&caller) {
            panic!("Anda sudah menyetujui proposal ini sebelumnya");
        }

        // Tambahkan anggota ini ke daftar penyetuju
        proposal.approvers.push_back(caller);

        // CEK SYARAT: Apakah sudah disetujui minimal 2 dari 3 anggota?
        if proposal.approvers.len() >= 2 {
            proposal.is_executed = true; // Tandai sudah cair

            // Proses pencairan (Transfer token)
            let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
            let token_client = token::Client::new(&env, &token_addr);
            
            token_client.transfer(&env.current_contract_address(), &proposal.recipient, &proposal.amount);
            
            // Simpan status terbaru
            env.storage().instance().set(&DataKey::Proposal(proposal_id), &proposal);
            return String::from_str(&env, "Disetujui! Syarat 2/3 terpenuhi, dana berhasil dicairkan.");
        }

        // Jika baru 1 orang yang setuju, simpan dan tunggu yang lain
        env.storage().instance().set(&DataKey::Proposal(proposal_id), &proposal);
        String::from_str(&env, "Persetujuan dicatat. Menunggu 1 persetujuan lagi.")
    }

    // 5. Lihat Detail Proposal (Transparansi)
    pub fn get_proposal(env: Env, proposal_id: u64) -> Proposal {
        env.storage().instance().get(&DataKey::Proposal(proposal_id))
            .expect("Proposal tidak ditemukan")
    }

    // --- Fungsi Bantuan Internal ---
    fn verify_member(env: &Env, caller: &Address) {
        let members: Vec<Address> = env.storage().instance().get(&DataKey::Members).unwrap();
        if !members.contains(caller) {
            panic!("Akses ditolak: Anda bukan anggota pengurus uang kas!");
        }
    }
}