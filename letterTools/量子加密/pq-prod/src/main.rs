// src/main.rs
use aws_lc_rs::kem::{Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_768};

/*
需要安装
win11：winget install NASM.NASM

Alice 把公钥发给 Bob。

Bob 调用 encapsulate(),得到 kem_ct 和 shared_secret。

Bob 用 HKDF 把 shared_secret 派生成 32 字节的 AES 密钥,再用 AES-256-GCM 加密消息。

Bob 发给 Alice 的数据包是 kem_ct + nonce + aead_ct。

Alice 用私钥解封装 kem_ct,得到同一个 shared_secret,再派生密钥并解密。


| 项       | 保密吗  | 角色                  |
| ------- | ---- | ------------------- |
| aes_key | 必须保密 | AES 的密钥,整套安全性都靠它    |
| nonce   | 公开   | 保证每次加密的结果不同         |
| Aad     | 公开   | 被认证、但不加密的元数据        |
| 明文消息    | 被加密  | 加密后变成 aead_ct       |
| kem_ct  | 公开   | 帮 Alice 还原出 aes_key |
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
