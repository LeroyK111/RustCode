// src/main.rs
use aws_lc_rs::kem::{Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_768};

/*
需要安装
win11：winget install NASM.NASM

*/

fn main() -> anyhow::Result<()> {
    // !用户1

    // 随机生成私钥(解封装密钥)
    let dk = DecapsulationKey::generate(&ML_KEM_768)?;
    //从私钥导出对应的公钥(封装密钥)对象。
    let ek_bytes = dk.encapsulation_key()?.key_bytes()?;

    println!("Public key = {:?}", ek_bytes.as_ref());

    // !用户2
    // 收到用户1的公钥
    let ek = EncapsulationKey::new(&ML_KEM_768, ek_bytes.as_ref())?;
    // 用公钥封装
    let (ct, bob_secret) = ek.encapsulate()?;

    println!("Ciphertext = {:?}", ct.as_ref());

    // 用户1:解封装
    let alice_secret = dk.decapsulate(Ciphertext::from(ct.as_ref()))?;

    assert_eq!(alice_secret.as_ref(), bob_secret.as_ref());
    println!(
        "ML-KEM-768 ok, secret len = {}",
        alice_secret.as_ref().len()
    );
    Ok(())
}
