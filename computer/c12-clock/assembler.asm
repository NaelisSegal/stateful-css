; The assembler, in the language it assembles.
; Text is file 0. Output goes from 0800 up to D7FF.
; R0 zero       R1 text place   R2 text length  R3 output place
; R4 character  R5 R6 scratch   R7 word         R8 digits to go
; R9 operand    RA AT offset    RB first pass   RC line
; RD error      RE stack        RF link
; Labels are at DC00, 37 for each first letter, holding
; address + 1. D800 to DBFF is never written, so it is zero.
AT 0000

; Move to 0000 first if running anywhere else.
 CL 000           ; RF = this place + 1
 IE F 01 @GO
 MV 1F
 AI 1 FF
 LI 2 00
 LW 3 @ZZ
 CP
 JX 0000

:GO
 LW 1 D800        ; clear the labels
 LW 2 DC00
 LW 3 03C2
 CP
 LN 2
 LI B 01

:PA               ; a pass over the text
 LI 1 00
 LW 3 0800
 LI A 00
 LI C 00

:NL               ; a line
 AI C 01
 LW 5 D800
 BA 35 @E6
:LI
 TX 41
 AI 1 01
 IE 4 20 @LI
 IE 4 0A @NL
 IE 4 3B @CM
 IE 4 3A @LB
 IE 4 00 @EN

 TX 51            ; two letters in one word
 AI 1 01
 LI 6 08
 SH 46
 OR 45
 LW 9 @TB
:FM
 LD 5 90
 BE 54 @FD
 AI 9 02
 NZ 5 @FM
 LI D 04          ; unknown mnemonic
 HL

:FD
 LD 5 91          ; prefix, digits, operand
 LI 6 08
 MV 75
 SR 76
 LI 6 04
 MV 85
 SR 86
 LI 4 0F
 AN 84
 MV 95
 AN 94
:DG
 JZ 8 @TL
 CL @HX
 SH 76
 OR 74
 AI 8 FF
 JP @DG

:TL               ; what follows the digits
 IE 9 00 @EM
 IE 9 01 @T1
 IE 9 02 @T2
 IE 9 03 @T3
 IE 9 04 @T4
 IE 9 07 @T4
 LI 5 80          ; IE and IN take 00 to 7F
 MV 65
 AN 57
 NZ 5 @SY
 IE 9 05 @T3
 OR 76            ; IN
:T3
 CL @PW
:T4
 LI 8 04
 CL @VA
 IN 9 07 @EM
 MV A7            ; AT
 SU AA3
 JP @TR

:T1               ; 8 bits from here
 LI 8 02
 JP @T6
:T2               ; 12 bits from here
 LI 8 03
:T6
 PU 7
 LI D 04
 MU D8D
 CL @VA
 LI 5 01
 SH 5D
 JZ 6 @T7
 SU 773           ; distance to the label
 SU 77A
 AI 7 FF
 NZ B @T8
 LI 6 01
 MV 45
 SR 46
 AD 447
 BL 45 @T8
 LI D 05          ; too far
 HL
:T8
 AI 5 FF
 AN 75
:T7
 PO 4
 SH 4D
 OR 74
:EM
 CL @PW

:TR               ; the rest of the line
 TX 41
 AI 1 01
 IE 4 0A @NL
 IE 4 20 @TR
 IE 4 3B @CM
 IE 4 00 @EN
:SY
 LI D 01          ; syntax
 HL
:CM
 TX 41
 AI 1 01
 IE 4 0A @NL
 IN 4 00 @CM

:EN               ; a zero: the end, or a zero byte
 BA 21 @SY
 JZ B @FI
 LI B 00
 JP @PA
:FI
 LI 7 01          ; a halt after the program
 CL @PW
 LI 1 00
 LI 2 00
 LI 3 00
 LI 4 00
 LI 5 00
 LI 6 00
 LI 7 00
 LI C 00
 LI 9 00
 LI A 00
 LI D 00
 LI F 00
 WT
 JX 0800

:LB               ; a label
 CL @SM
 JZ B @TR
 LD 6 50
 NZ 6 @E2
 AD 63A
 AI 6 01
 ST 650
 JP @TR
:E2
 LI D 02          ; used twice
 HL
:E6
 LI D 06          ; output full
 HL

:PW               ; put R7 out
 NZ B @PX
 ST 730
:PX
 AI 3 01
 RT

:HX               ; R4 = next hex digit
 TX 41
 AI 1 01
 IE 4 20 @HX
:HY
 AI 4 D0
 LI 5 0A
 BL 45 @HR
 AI 4 F9
 BL 45 @SY
 LI 5 10
 BA 45 @SY
:HR
 RT

:VA               ; R7 = R8 digits, or a label and R6 = 1
 PU F
 LI 7 00
:VB
 TX 41
 AI 1 01
 IE 4 20 @VB
 IE 4 40 @VL
 LI 6 04
:VD
 CL @HY
 SH 76
 OR 74
 AI 8 FF
 JZ 8 @VE
 TX 41
 AI 1 01
 JP @VD
:VE
 LI 6 00
 PO F
 RT
:VL
 CL @SM
 LD 7 50
 LI 6 01
 PO F
 NZ 7 @VF
 NZ B @VF
 LI D 03          ; no such label
 HL
:VF
 AI 7 FF
 RT

:SM               ; R5 = where a label's address is kept
 TX 41
 AI 1 01
 AI 4 BF
 LI 5 1A
 BA 45 @SY
 LI 6 25
 MU 546
 TX 41
 AI 4 D0
 LI 6 0A
 BL 46 @S1
 AI 4 EF
 LI 6 1A
 BA 46 @S2
 AI 4 0A
:S1
 AI 1 01
 AD 554
 AI 5 01
:S2
 LW 6 DC00
 AD 556
 RT

; Letters, then prefix (8 bits), digits (4), operand (4):
; 0 none, 1 near, 2 far, 3 second word, 4 only a word,
; 5 IE, 6 IN, 7 AT
:TB
 DW 4C49          ; LI
 DW 0130
 DW 4149          ; AI
 DW 0330
 DW 484C          ; HL
 DW 0100
 DW 4945          ; IE
 DW 0F35
 DW 5458          ; TX
 DW 0A20
 DW 4457          ; DW
 DW 0004
 DW 434C          ; CL
 DW 0E02
 DW 4A50          ; JP
 DW 0D02
 DW 4C44          ; LD
 DW 0430
 DW 5354          ; ST
 DW 0530
 DW 4C57          ; LW
 DW 0113
 DW 4D56          ; MV
 DW 0120
 DW 4E5A          ; NZ
 DW 0C11
 DW 4A5A          ; JZ
 DW 0B11
 DW 5254          ; RT
 DW 0300
 DW 5055          ; PU
 DW 0610
 DW 504F          ; PO
 DW 0710
 DW 4144          ; AD
 DW 0630
 DW 5355          ; SU
 DW 0730
 DW 4245          ; BE
 DW 0B23
 DW 424E          ; BN
 DW 0D23
 DW 424C          ; BL
 DW 0E23
 DW 4241          ; BA
 DW 0F23
 DW 494E          ; IN
 DW 0F36
 DW 5348          ; SH
 DW 0720
 DW 5352          ; SR
 DW 0820
 DW 414E          ; AN
 DW 0420
 DW 4F52          ; OR
 DW 0520
 DW 5852          ; XR
 DW 0620
 DW 4E54          ; NT
 DW 0920
 DW 4C54          ; LT
 DW 0220
 DW 534C          ; SL
 DW 0320
 DW 4551          ; EQ
 DW 0C20
 DW 4D55          ; MU
 DW 0830
 DW 4456          ; DV
 DW 0930
 DW 4D44          ; MD
 DW 0A30
 DW 5741          ; AW
 DW 0233
 DW 4C4E          ; LN
 DW 0210
 DW 5446          ; TF
 DW 0310
 DW 4A52          ; JR
 DW 0410
 DW 4352          ; CR
 DW 0510
 DW 4A58          ; JX
 DW 0603
 DW 4358          ; CX
 DW 0703
 DW 4350          ; CP
 DW 0400
 DW 4354          ; CT
 DW 0500
 DW 4154          ; AT
 DW 0007
 DW 4B59          ; KY
 DW 0810
 DW 5754          ; WT
 DW 0200
 DW 0000
:ZZ
