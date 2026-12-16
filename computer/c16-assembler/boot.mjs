// Each entry is one literal C16 word, in address order. The builder never
// resolves a name, mnemonic or branch. All addresses in these comments are hex.
// R0=zero, R1=source ptr, R2=output ptr, R3=end, R4=label/name,
// R5=address, R6=temp, R7=mnemonic table ptr, R8=table end,
// R9=16, RA=template, RB=operand, RC=temp, RD=label base,
// RE=row, RF=status. Word FD is the monitor mailbox, FE the fault line.
export const firmware = [
 // 00   zero     scan    status   labels   base     limit    clear    ++
       '1000     1F01    FFFD     15A0     1DA0     13B0     4050     2501',
 // 08   test     loop    start    dest     limit    row      line     label
       '6653     B606    11C0     12B0     13FC     1E01     FEFE     3410',
 // 10   skip     index   base+id  read     dup?     bind     advance  dest++
       'A416     24FF    55D4     3650     B664     4250     2105     2201',
 // 18   line++   test    loop     emit     status   start    dest     row
       '2E01     6613    B60E     1F02     FFFD     11C0     12B0     1E01',
 // 20   radix    namesEnd line    name     fast NO      read     match?   found
       '1910     1882    FEFE     3411     C094     3670     6664     A62D',
 // 28   next     limit   retry    missing  fault    +18      template reg
       '2701     6678    B625     1F05     C067     2712     3A70     3B12',
 // 30   A<<4     B        +B       <<4      C        +C       256      HL check
       '7BB9     3C13     5BBC     7BB9     3C14     5BBC     7799     C09A',
 // 38   /256     /16      op==A?   yes      op==B?   yes      op==C?   yes
       '86A7     8669     26F6     A644     26FF     A644     26FF     A644',
 // 40   WAIT?    test     no       drop A,B low      base     lookup   defined?
       'E693     66A6     B64B     9BB9     9CB9     55DC     3650     A669',
 // 48   low byte A<<8     target     build    store    advance  dest++   line++
       '9CB7     6BBC     5BB6     5AAB     4A20     2105     2201     2E01',
 // 50   test     next     guard    stop     ready    status   zero     ...
       '6613     B622     E692     4620     1F03     FFFD     1100     1200',
 // 58
       '1300     1400     1500     1600     1700     1800     1900     1A00',
 // 60   clean up via jump to 6C                dup                status
       '1B00     1C00     1D00     C06C     1F04     C067     0000     FFFD',
 // 68   fault    undef    fault                      clear    clear   ready
       '0200     1F06     C067     0000     1E00     1F00     01B0     0000',
 // 70   LI       AI       LD       ST       AD       SU       MU       DV
       '4C49     4149     4C44     5354     4144     5355     4D55     4456',
 // 78   MD       JZ       NZ       JP       IN       RD       WR       NO
       '4D44     4A5A     4E5A     4A50     494E     5244     5752     4E4F',
 // 80   HL       WT       templates
       '484C     5754     1000     2000     3000     4000     5000     6000',
 // 88
       '7000     8000     9000     A000     B000     C000     D000     E000',
 // 90
       'F000     0000     0200     0100     E67F     6646     B69E     1A00',
 // 98   emit NO      spare    HL?      compare  emit HL  next     lookup   scan
       'C04C     0000     E692     66A6     A64C     C038     1770     C025',
].flatMap(line=>line.trim().split(/\s+/).map(w=>parseInt(w,16)));
// 12 records, five words apiece. Blank labels are zero. Label 0..F is
// stored as 1..16 so that a blank field and 0 are distinct. Mnemonics
// are two literal ASCII bytes. Operand nibbles are separate words.
export const demo=[
 [0,0x4C49,1,0,10],  // LI 1 0A
 [0,0x4C49,2,0,0],   // LI 2 00
 [0,0x4A5A,1,0,15],  // JZ 1 F
 [1,0x4144,2,2,1],   // 0: AD 2 2 1
 [0,0x4149,1,15,15], // AI 1 FF
 [0,0x4E5A,1,0,0],   // NZ 1 0
 [16,0x5752,2,15,12],// F: WR 2 FC
 [0,0x484C,0,0,0],
 [0,0x4E4F,0,0,0],[0,0x4E4F,0,0,0],[0,0x4E4F,0,0,0],[0,0x4E4F,0,0,0]
];
if(firmware.length!==160||demo.flat().length!==60)throw Error('Wrong image size');
