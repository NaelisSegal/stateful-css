// C12 boot image, literal hex. Numbers on the left are word addresses.
// R0 zero, R1 source, R2 end, R3 destination, R4 char, R5/R6 scratch,
// R7 accumulator, R8 remaining nibbles, R9 table, RA radix, RB LF,
// RC pass, RD temporary address, RE line, RF link.
export const firmware = [
 // 000   clear symbol table 300..319, then start pass one
 'F300 151A 50D0 3D01 35FF C5FC 1A10 1B0A',
 // 008   reset pointers, line 1. Test for end of input.
 '1100 2104 1300 2308 1E01 7512 B521 4410',
 // 010   blank? label? otherwise either skip or assemble.
 '754B B51A 0154 35C6 B50B CC32 3301 7512',
 // 018   skip to LF or EOF
 'B517 4410 3101 754B C5FA D02D 0000 0000',
 // 020   consume : and read symbol address. Bind once on first pass.
 '3101 E0B0 CC04 45D0 C521 53D0 0000 7512',
 // 028   require LF or EOF
 'B507 4410 754B C503 3101 3E01 D00D D0D0',
 // 030   rewind for pass two, or emit guard HALT and clear registers
 'CC02 1C01 D008 1501 5530 1100 1200 1300',
 // 038
 '1400 1500 1600 1700 1800 1900 1A00 1B00',
 // 040   WAIT before entering code
 '1C00 1D00 1E00 1F00 0002 D800 D0D1 D0D0',
 // 048   read two ASCII chars as one word. Look up mnemonic at 100.
 '3101 7512 B5FC 1508 0745 4510 6445 3101',
 // 050
 '1900 2901 4590 B57F 7554 B502 3903 D052',
 // 058   prefix, length. Read operands until LF or end of source.
 '4791 4892 7512 B51C 4410 754B B519 3101',
 // 060   skip space, check @, otherwise decode a hex digit
 '0154 35E0 B5F7 0154 35C0 B522 B869 34D0',
 // 068   0..9, A..F. Check as unsigned.
 '150A 0164 0265 C608 0154 35EF 1606 0256',
 // 070
 'B55F 34F9 0000 0000 877A 6774 38FF D05A',
 // 078   store result, then advance to next line
 'C857 5730 3301 D027 0000 0000 0000 0000',
 // 080
 '0000 0000 0000 0000 0000 0000 0000 0000',
 // 088   @A absolute (JP, CL, LA) or relative (JZ, NZ)
 'E0B0 44D0 B447 1503 7558 C512 0157 160D',
 // 090
 '0256 C53E 0000 0000 0000 0000 0000 0000',
 // 098
 '1540 8775 8775 6774 1800 D05A 0000 0000',
 // 0A0   relative operand, validate the opcode nibble B or C
 '1502 7558 C52D 0157 1604 0856 35F5 B502',
 // 0A8   signed displacement fits if (delta + 128) mod 65536 < 256
 '35FF C526 7443 34FF 0154 357F 3501 D0C0',
 // 0B0   one uppercase A..Z. Return address of symbol in RD.
 '7512 B51E 4410 3101 34BF 0000 0000 151A',
 // 0B8
 '0164 0265 B515 F300 6DD4 0003 0000 0000',
 // 0C0
 '1600 2601 0256 B510 A446 8776 6774 1800',
 // 0C8
 'D05A 0000 0000 0000 0000 0000 0000 0000',
 // 0D0   syntax, duplicate, missing, mnemonic, displacement
 '0001 0001 0001 0001 0001 0001 0001 0001',
 // 0D8..0FF
 '0000 0000 0000 0000 0000 0000 0000 0000',
 '0000 0000 0000 0000 0000 0000 0000 0000',
 '0000 0000 0000 0000 0000 0000 0000 0000',
 '0000 0000 0000 0000 0000 0000 0000 0000',
 '0000 0000 0000 0000 0000 0000 0000 0000',
 // 100   two ASCII bytes, prefix, number of hex nibbles
 '4C49 0001 0003', // LI
 '484C 0001 0000', // HL
 '4C41 000F 0003', // LA
 '5354 0005 0003', // ST
 '4144 0006 0003', // AD
 '4149 0003 0003', // AI
 '4E5A 000C 0003', // NZ
 '434C 000E 0003', // CL
 '5254 0003 0000', // RT
 '4C44 0004 0003', // LD
 '4849 0002 0003', // HI
 '5355 0007 0003', // SU
 '4D55 0008 0003', // MU
 '4456 0009 0003', // DV
 '4D44 000A 0003', // MD
 '4A5A 000B 0003', // JZ
 '4A50 000D 0003', // JP
 '4E4F 0000 0000', // NO
 '5754 0002 0000', // WT
 '4D56 0001 0002', // MV
 '4C54 0002 0002', // LT
 '534C 0003 0002', // SL
 '414E 0004 0002', // AN
 '4F52 0005 0002', // OR
 '5852 0006 0002', // XR
 '5348 0007 0002', // SH
 '5352 0008 0002', // SR
 '4E54 0009 0002', // NT
 '4A52 000A 0002', // JR
 '4352 000B 0002', // CR
 '4551 000C 0002', // EQ
 '4457 0000 0004', // DW
 '0000'
];
