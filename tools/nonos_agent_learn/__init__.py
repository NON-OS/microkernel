# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""A LoRA adapter from the verified examples of the forge, trained offline on the
the processor of the machine. Each example is the conversation a coder was given
and the answer that merged green; the adapter is trained on the answers
only. the convert_lora_to_gguf.py of llama.cpp turns it into the GGUF the forge
engine lays over the model (the third word of a models line)."""
