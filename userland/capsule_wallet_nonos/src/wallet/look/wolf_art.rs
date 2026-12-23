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

//! The wolf with its joint, in ASCII, byte for byte as LONEWOLF's
//! src/ui/wolf_art.rs has it (NON-OS/lonewolf-wallet at 68d63a5, made there
//! by art/ascii.py); do not edit by hand. The wolf head is "Wolf head" by
//! Lorc, game-icons.net, under CC BY 3.0 (assets/wolf/CREDITS.txt). KIND
//! names what each character is: 1 the wolf, 2 the paper, 3 the ember, 4
//! the smoke, 0 nothing.

pub const WOLF: [&str; 30] = [
    "                                                                   '_     _",
    "                                                                   '__    '",
    "                                                                    '_   _'",
    "                                                                    ';___' ",
    "                  _m,                                                ';;'  ",
    "                  m@@_                                               _;;_  ",
    "                 $@mMm_                                             _;;;,  ",
    "                .@mmmmm                                             ,;;;,  ",
    "                ?@m$4mmm                                            ;**;'  ",
    "                ?@m%%e4mUmmmM@@@mmwy;_       _____;;;;;;;,          ;**^   ",
    "  ,_;;;;;;;___  ^mU%y}TTTTGU%mC^?*Tmm@mw%mmmmmmmmmmmmmmm@F          ;**    ",
    "    ^Tm@@@mmmMm  Tm%TeTyTTTTeGmx_   ;mU%T%%we4%%y%%T4G%m@.         ,*+^    ",
    "        *mmmmmm} _mmw%TTo4TTTT4Gmm%mG%yGGyGUm*GmFTmm^TmP.          '*^     ",
    "          ?$%T4%GmGG%%e%y}T}}TTTTeTe%G$mF mm. m* .F. .*        __;+mmm,    ",
    "      _xmmmGT}T%%T%$m*^Tw%TTTTyTTTTTT%mF            ___;+xywmmmmmm@@@@C    ",
    "    xmmmmG%%T}{TT%mm* _mUTTTTTTT}TTTy%m      ,  _, ^mmmmmm4TF**^^^..,.     ",
    "  y@@mmmmw%TTTT}%%m* _mmGy}{{TTTTT}TTe$ vm__4m_xm$_mm}                     ",
    ",FTT?^^^^?2TeT3$mm* _mmmmwyTTTffTTT}TT{{$G%%$%G%%%mmm                      ",
    "       ;4m%%TTe%m*       +$eyy{{T%y{ww$m$mmmmmG%TT4T                       ",
    "     ;mmm4TTTT{$^_+y4m#  4mG%wmmmmFf*^^^..                                 ",
    "    4mm%%eTTTTTT%%TmmmL _@mmF*^.                                           ",
    "  _mm%eyTTTy{yTTTTT%mm  *^                                                 ",
    " ,mmmmmmmm$w4eyTTTyTmf  _i*                                                ",
    "_mmT*^,..  _e%TTTTTTT_xm@F                                                 ",
    "          _mU}y{}y}T%%Gmm                                                  ",
    "          mmG%mm4*,Gw{%m^                                                  ",
    "         {mmmmF^   TmGmm                                                   ",
    "        _MmmF.     .mmmL                                                   ",
    "        {@F.        ^m@.                                                   ",
    "        *.            %                                                    ",
];

pub const KIND: [&str; 30] = [
    "000000000000000000000000000000000000000000000000000000000000000000044000000",
    "000000000000000000000000000000000000000000000000000000000000000000044400004",
    "000000000000000000000000000000000000000000000000000000000000000000004400044",
    "000000000000000000000000000000000000000000000000000000000000000000004444440",
    "000000000000000000111000000000000000000000000000000000000000000000000444400",
    "000000000000000000111100000000000000000000000000000000000000000000000444400",
    "000000000000000001111110000000000000000000000000000000000000000000004444400",
    "000000000000000011111110000000000000000000000000000000000000000000004444400",
    "000000000000000011111111000000000000000000000000000000000000000000004444400",
    "000000000000000011111111111111111111110000000111111111111100000000004444000",
    "001111111111110011111111111111111111111111111111111111111100000000004440000",
    "000011111111111001111111111111111000111111111111111111111100000000044440000",
    "000000001111111101111111111111111111111111111111111111111000000000044400000",
    "000000000011111111111111111111111111111110111011011101100000000222333330000",
    "000000111111111111111111111111111111111100000000000022222222222222333330000",
    "000011111111111111111011111111111111111000000100110222222222222222233300000",
    "001111111111111111110111111111111111111011111111111111000000000000000000000",
    "111111111111111111101111111111111111111111111111111110000000000000000000000",
    "000000011111111111000000011111111111111111111111111100000000000000000000000",
    "000001111111111111111110011111111111111111000000000000000000000000000000000",
    "000011111111111111111110111111110000000000000000000000000000000000000000000",
    "001111111111111111111100110000000000000000000000000000000000000000000000000",
    "011111111111111111111100111000000000000000000000000000000000000000000000000",
    "111111111001111111111111110000000000000000000000000000000000000000000000000",
    "000000000011111111111111100000000000000000000000000000000000000000000000000",
    "000000000011111111111111100000000000000000000000000000000000000000000000000",
    "000000000111111100011111000000000000000000000000000000000000000000000000000",
    "000000001111110000011111000000000000000000000000000000000000000000000000000",
    "000000001111000000001111000000000000000000000000000000000000000000000000000",
    "000000001100000000000010000000000000000000000000000000000000000000000000000",
];
