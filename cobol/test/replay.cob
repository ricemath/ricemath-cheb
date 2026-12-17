*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Given each routine of the C header that COBOL can call, when it is called with the cases of the
*> fixture replay file, then the status, the result bits and the error field equal the expected ones.
*> RICEMATH_CHEB_RESULTS names the replay file. Callback routines (from_fn*) are not replayed.
IDENTIFICATION DIVISION.
PROGRAM-ID. replay.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMCHEB-STATUS.cpy".
COPY "RMCHEB-DETAIL.cpy".
COPY "RMCHEB-TYPES.cpy".
01 RESULTS-PATH        PIC X(4096).
01 LINE-REC            PIC X(70000).
01 F-KIND              PIC X(8).
01 F-ROUTINE           PIC X(48).
01 F-CASE              PIC X(64).
01 F-FN                PIC X(16).
01 F-ARGS              PIC X(70000).
01 F-STATUS            PIC X(8).
01 F-WANT              PIC X(70000).
01 F-FIELD             PIC X(32).
01 C-ARGS              PIC 9(9) COMP-5.
01 C-WANT              PIC 9(9) COMP-5.
01 SYM                 PIC X(64).
01 ARG-TABLE.
    05 ARG-X            PIC X(8) OCCURS 4200.
01 ARG-D-TABLE REDEFINES ARG-TABLE.
    05 ARG-D            USAGE COMP-2 OCCURS 4200.
01 WANT-TABLE.
    05 WANT-X           PIC X(8) OCCURS 4200.
01 WANT-F-TABLE REDEFINES WANT-TABLE.
    05 WANT-D           USAGE COMP-2 OCCURS 4200.
01 OUT-TABLE.
    05 OUT-X            PIC X(8) OCCURS 20000.
01 OUT-D-TABLE REDEFINES OUT-TABLE.
    05 OUT-D            USAGE COMP-2 OCCURS 20000.
01 WORK-TABLE.
    05 WORK-D           USAGE COMP-2 OCCURS 70000.
01 H-TABLE.
    05 H-D              USAGE COMP-2 OCCURS 66000.
01 ARG-F-TABLE.
    05 ARG-F            USAGE COMP-1 OCCURS 4200.
01 OUT-F-TABLE.
    05 OUT-F            USAGE COMP-1 OCCURS 20000.
01 OUT-FX-TABLE REDEFINES OUT-F-TABLE.
    05 OUT-FX           PIC X(4) OCCURS 20000.
01 WANT-F-TABLE2.
    05 WANT-F           USAGE COMP-1 OCCURS 4200.
01 WANT-FX-TABLE REDEFINES WANT-F-TABLE2.
    05 WANT-FX          PIC X(4) OCCURS 4200.
01 WORK-F-TABLE.
    05 WORK-FD          USAGE COMP-1 OCCURS 70000.
01 RC                  USAGE BINARY-LONG SIGNED.
01 KIND                USAGE BINARY-LONG SIGNED.
01 WANT-STATUS         USAGE BINARY-LONG SIGNED.
01 NA                  USAGE BINARY-DOUBLE SIGNED.
01 NW                  USAGE BINARY-DOUBLE SIGNED.
01 NN                  USAGE BINARY-DOUBLE SIGNED.
01 MM                  USAGE BINARY-DOUBLE SIGNED.
01 DD                  USAGE BINARY-DOUBLE SIGNED.
01 LA                  USAGE BINARY-DOUBLE SIGNED.
01 LB                  USAGE BINARY-DOUBLE SIGNED.
01 LO                  USAGE BINARY-DOUBLE SIGNED.
01 LW                  USAGE BINARY-DOUBLE SIGNED.
01 CNT                 USAGE BINARY-DOUBLE UNSIGNED.
01 OUT-N               USAGE BINARY-DOUBLE SIGNED.
01 DUMMY               USAGE BINARY-DOUBLE SIGNED VALUE 0.
01 YV                  USAGE COMP-2.
01 YF                  USAGE COMP-1.
01 ROWS                PIC 9(9) VALUE 0.
01 SKIPPED             PIC 9(9) VALUE 0.
01 FAILURES            PIC 9(9) VALUE 0.
01 EXPECTED-ROWS       PIC 9(9) VALUE 0.
01 EOF-FLAG            PIC X VALUE "N".
01 RAN                 PIC X.
01 I                   USAGE BINARY-LONG SIGNED.
01 J                   USAGE BINARY-LONG SIGNED.
01 POS                 USAGE BINARY-LONG SIGNED.
01 HI                  USAGE BINARY-LONG SIGNED.
01 LOW                 USAGE BINARY-LONG SIGNED.
01 BYTEV               USAGE BINARY-LONG SIGNED.
01 CH                  PIC X.
01 NIB                 USAGE BINARY-LONG SIGNED.
01 SAME-FLAG           PIC X.
01 GOT-FIELD           PIC X(32).
01 TAB                 PIC X VALUE X"09".
01 SHOWN               PIC 9(9) VALUE 0.
01 EDIT-N              PIC -(9)9.

PROCEDURE DIVISION.
MAIN.
    ACCEPT RESULTS-PATH FROM ENVIRONMENT "RICEMATH_CHEB_RESULTS"
    IF RESULTS-PATH = SPACES
        DISPLAY "replay: SKIPPED, RICEMATH_CHEB_RESULTS is not set"
        STOP RUN
    END-IF
    CALL "replay_file" USING RESULTS-PATH
    STOP RUN.
END PROGRAM replay.
