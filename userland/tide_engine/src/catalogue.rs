// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The model set (MODELS.md) as data: each file by tier, name, length and
//! SHA-256. A model split across files is the files of its tier in order; it is
//! named by the digest of its first file. The engine opens only what this lists.

pub struct Entry {
    pub tier: &'static str,
    pub file: &'static str,
    pub bytes: u64,
    /// Lower-case hex, as MODELS.md writes it.
    pub sha256: &'static str,
}

impl Entry {
    /// The bytes of the digest; None if the text is not 64 lower-case hex digits.
    pub fn digest(&self) -> Option<[u8; 32]> {
        hex32(self.sha256)
    }
}

/// 64 lower-case hex digits as 32 bytes; None for anything else.
pub fn hex32(text: &str) -> Option<[u8; 32]> {
    let b = text.as_bytes();
    let nibble = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    if b.len() != 64 {
        return None;
    }
    for (o, pair) in out.iter_mut().zip(b.chunks_exact(2)) {
        *o = nibble(pair[0])? << 4 | nibble(pair[1])?;
    }
    Some(out)
}

#[rustfmt::skip]
pub const MODELS: &[Entry] = &[
    Entry { tier: "r1-qwen-7b", file: "DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf", bytes: 4683073248, sha256: "78272d8d32084548bd450394a560eb2d70de8232ab96a725769b1f9171235c1c" },
    Entry { tier: "r1-qwen-14b", file: "DeepSeek-R1-Distill-Qwen-14B-Q4_K_M.gguf", bytes: 8988109984, sha256: "67a7933cf2ad596a393c8e13b30bc4da2d50b283e250b78554aed18817eca31c" },
    Entry { tier: "r1-qwen-32b", file: "DeepSeek-R1-Distill-Qwen-32B-Q4_K_M.gguf", bytes: 19851335584, sha256: "ca171ca03554ee20cf67ad6b540610ae7eabb95af00c0abd36bb73542e140fb5" },
    Entry { tier: "r1-llama-70b", file: "DeepSeek-R1-Distill-Llama-70B-Q4_K_M.gguf", bytes: 42520396448, sha256: "952ff479c48ac3ece81fb6d9a5a03bfeac215e6caac780fbe91ff8cb0e05bcf3" },
    Entry { tier: "coder-1.5b", file: "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf", bytes: 1117320768, sha256: "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046" },
    Entry { tier: "coder-7b", file: "qwen2.5-coder-7b-q4_k_m-00001-of-00002.gguf", bytes: 3993201376, sha256: "89f120544682078148c5a86117de9af3a65c339111262f2d3ff01d80d48b14be" },
    Entry { tier: "coder-7b", file: "qwen2.5-coder-7b-q4_k_m-00002-of-00002.gguf", bytes: 689872288, sha256: "0183b3c850cfa96c31082c3af0123115300d3f62798c4448fa8f57bd0eac05e0" },
    Entry { tier: "coder-14b", file: "qwen2.5-coder-14b-q4_k_m-00001-of-00002.gguf", bytes: 8000444480, sha256: "310a553a856d7b238c05ed1b0cb877c4dca5b65c2286324854a1397149a00af2" },
    Entry { tier: "coder-14b", file: "qwen2.5-coder-14b-q4_k_m-00002-of-00002.gguf", bytes: 987665920, sha256: "7a52538b39090d99ce93b1b05a406b805427171f890dbef8684c57fb28b2d96a" },
    Entry { tier: "coder-32b", file: "qwen2.5-coder-32b-q4_k_m-00001-of-00003.gguf", bytes: 7990120512, sha256: "0a9145d25318b7584094e77044cc256bc9f1374c8f168a3812119242b456f69b" },
    Entry { tier: "coder-32b", file: "qwen2.5-coder-32b-q4_k_m-00002-of-00003.gguf", bytes: 7943826304, sha256: "de1e27aa436e0856582eed095418fd3db8538b0d5d6e71b6362208b3a7f6d16f" },
    Entry { tier: "coder-32b", file: "qwen2.5-coder-32b-q4_k_m-00003-of-00003.gguf", bytes: 3917389312, sha256: "4d893bec57ae6b2c898c0f2f0f9804a5d855dc7091255b76f3671cb8787919fe" },
    Entry { tier: "coder-v2-lite", file: "DeepSeek-Coder-V2-Lite-Instruct-Q4_K_M.gguf", bytes: 10364416768, sha256: "603bd3f8a0281d16571da7c08bd661ee17ff0d1be6fcbd1b42242da257ef0bb8" },
    Entry { tier: "coder-0.5b", file: "qwen2.5-coder-0.5b-q4_k_m.gguf", bytes: 491400064, sha256: "1d9614638d18024d0fbb36575a15f1302a3adf044df10345688ec4f6e1c4ff32" },
    Entry { tier: "qwen3-4b", file: "Qwen3-4B-Q4_K_M.gguf", bytes: 2497280256, sha256: "7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5" },
    Entry { tier: "qwen3-8b", file: "Qwen3-8B-Q4_K_M.gguf", bytes: 5027783488, sha256: "d98cdcbd03e17ce47681435b5150e34c1417f50b5c0019dd560e4882c5745785" },
    Entry { tier: "qwen3-30b-a3b", file: "Qwen3-30B-A3B-Q4_K_M.gguf", bytes: 18556685824, sha256: "0d003f6662faee786ed5da3e31b29c978de5ae5d275c8794c606a7f3c01aa8f5" },
    Entry { tier: "prover-7b", file: "DeepSeek-Prover-V2-7B-Q4_K_M.gguf", bytes: 4223362304, sha256: "1f6039c37ea4197436b3f4fa707afbb83a285c9173a60583e5df063ba432b2d9" },
    Entry { tier: "qwen3-0.6b", file: "Qwen3-0.6B-Q8_0.gguf", bytes: 639446688, sha256: "9465e63a22add5354d9bb4b99e90117043c7124007664907259bd16d043bb031" },
    Entry { tier: "qwen3-1.7b", file: "Qwen3-1.7B-Q8_0.gguf", bytes: 1834426016, sha256: "061b54daade076b5d3362dac252678d17da8c68f07560be70818cace6590cb1a" },
];

/// The files of the model `sha256` names, in order, if the set holds it.
pub fn files(sha256: &[u8; 32]) -> Option<&'static [Entry]> {
    let at = MODELS.iter().position(|e| e.digest() == Some(*sha256))?;
    let tier = MODELS[at].tier;
    let first = MODELS.iter().position(|e| e.tier == tier)?;
    let n = MODELS[first..].iter().take_while(|e| e.tier == tier).count();
    (at == first).then(|| &MODELS[first..first + n])
}
