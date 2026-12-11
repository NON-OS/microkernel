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
//! The model families the engine runs and the shapes they differ in.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    /// Qwen2 and Qwen2.5: biases on Q, K and V.
    Qwen2,
    /// Qwen3: no biases, an RMS norm on each head of Q and K.
    Qwen3,
    /// Llama and the DeepSeek-R1 Llama distillation.
    Llama,
    /// Qwen3 mixture of experts: Qwen3 attention, and a router choosing
    /// a few of many feed-forward experts for each token.
    Qwen3Moe,
    /// DeepSeek-V2: attention through a compressed latent, YaRN
    /// stretched rotary, and experts beside shared ones.
    DeepSeek2,
}

/// How rotary embedding pairs the dimensions of a head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RopeStyle {
    /// Dimension i with i + head_dim / 2: Qwen.
    Neox,
    /// Dimension 2i with 2i + 1: Llama.
    Normal,
}

/// A mixture of experts' shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Experts {
    pub count: usize,
    /// Experts each token uses.
    pub used: usize,
    /// One expert feed-forward width.
    pub n_ff: usize,
    /// Shared experts every token goes through: DeepSeek-V2 two.
    pub shared: usize,
    /// Whether the chosen experts' weights are divided by their sum
    /// (Qwen3), or kept as the softmax gave them (DeepSeek-V2).
    pub norm: bool,
    /// The chosen experts' weights are multiplied by this.
    pub scale: f32,
    /// Whether experts are scored by a sigmoid (DeepSeek-V3) rather than
    /// a softmax over every expert.
    pub sigmoid: bool,
    /// Equal groups of experts, and how many of them a token chooses from.
    pub groups: usize,
    pub groups_used: usize,
}
