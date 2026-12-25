*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Given each routine of the C header that COBOL can call, when it is called with the cases of the
*> fixture replay file, then the status, the result bits and the error field equal the expected ones.
*> RICEMATH_CHEB_RESULTS names the replay file. Callback routines (from_fn*) are not replayed.
IDENTIFICATION DIVISION.
PROGRAM-ID. replay.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT RESULTS ASSIGN TO DYNAMIC RESULTS-PATH ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD RESULTS.
01 LINE-REC            PIC X(70000).
WORKING-STORAGE SECTION.
COPY "RMCHEB-STATUS.cpy".
COPY "RMCHEB-DETAIL.cpy".
COPY "RMCHEB-TYPES.cpy".
01 RESULTS-PATH        PIC X(4096).
01 F-R               PIC X(8).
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
    05 WORK-D           USAGE COMP-2 OCCURS 200000.
01 H-TABLE.
    05 H-D              USAGE COMP-2 OCCURS 66000.
01 H-X-TABLE REDEFINES H-TABLE.
    05 H-X              PIC X(8) OCCURS 66000.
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
    05 WORK-FD          USAGE COMP-1 OCCURS 200000.
*> Four float arguments BY VALUE: each needs its own packed item (see RMCHEB-TYPES.cpy).
01 AP-A1.
    05 AP-V1 USAGE COMP-1.
    05 FILLER PIC X(4) VALUE LOW-VALUES.
01 AP-P1 REDEFINES AP-A1 USAGE COMP-2.
01 AP-A2.
    05 AP-V2 USAGE COMP-1.
    05 FILLER PIC X(4) VALUE LOW-VALUES.
01 AP-P2 REDEFINES AP-A2 USAGE COMP-2.
01 AP-A3.
    05 AP-V3 USAGE COMP-1.
    05 FILLER PIC X(4) VALUE LOW-VALUES.
01 AP-P3 REDEFINES AP-A3 USAGE COMP-2.
01 AP-A4.
    05 AP-V4 USAGE COMP-1.
    05 FILLER PIC X(4) VALUE LOW-VALUES.
01 AP-P4 REDEFINES AP-A4 USAGE COMP-2.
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
01 P1 USAGE POINTER.
01 P2 USAGE POINTER.
01 P3 USAGE POINTER.
01 P4 USAGE POINTER.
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
01 HCH                  PIC X.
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
    OPEN INPUT RESULTS
    PERFORM UNTIL EOF-FLAG = "Y"
        READ RESULTS
            AT END MOVE "Y" TO EOF-FLAG
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE RESULTS
    MOVE ROWS TO EDIT-N
    DISPLAY "replay: " FUNCTION TRIM(EDIT-N) " cases, " WITH NO ADVANCING
    MOVE FAILURES TO EDIT-N
    DISPLAY FUNCTION TRIM(EDIT-N) " differences, " WITH NO ADVANCING
    MOVE SKIPPED TO EDIT-N
    DISPLAY FUNCTION TRIM(EDIT-N) " not replayed (callback routines and some f32 routines)"
    IF ROWS NOT = EXPECTED-ROWS
        DISPLAY "replay: the case count differs from END"
        MOVE 1 TO RETURN-CODE
    END-IF
    IF FAILURES NOT = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    IF RETURN-CODE NOT = 0 AND RETURN-CODE NOT = 1
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-LINE.
    IF LINE-REC(1:4) = "END "
        MOVE FUNCTION NUMVAL(LINE-REC(5:20)) TO EXPECTED-ROWS
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO F-R F-KIND F-ROUTINE F-CASE F-FN F-ARGS F-STATUS F-WANT F-FIELD
    UNSTRING LINE-REC DELIMITED BY TAB INTO
        F-R F-KIND F-ROUTINE F-CASE F-FN
        F-ARGS COUNT IN C-ARGS F-STATUS F-WANT COUNT IN C-WANT F-FIELD
    END-UNSTRING
    ADD 1 TO ROWS
    IF F-FIELD = "-"
        MOVE SPACES TO F-FIELD
    END-IF
    MOVE FUNCTION NUMVAL(F-STATUS) TO WANT-STATUS
    PERFORM DECODE-ARGS
    PERFORM DECODE-WANT
    MOVE "Y" TO RAN
    MOVE SPACES TO SYM
    IF F-KIND = "f32"
        PERFORM RUN-F32
    ELSE
        PERFORM RUN-F64
    END-IF
    IF RAN = "N"
        ADD 1 TO SKIPPED
        EXIT PARAGRAPH
    END-IF
    PERFORM COMPARE-RESULT.

*> The columns of the replay file are: R, kind, routine, case, test function, arguments, status, results, field.
*> The first UNSTRING target takes the letter R and the second the kind (f64 or f32).

HEX-VALUE.
    COMPUTE NIB = FUNCTION ORD(HCH) - 1
    IF NIB <= 57
        SUBTRACT 48 FROM NIB
    ELSE
        SUBTRACT 87 FROM NIB
    END-IF.

DECODE-ARGS.
    MOVE 0 TO NA
    IF C-ARGS >= 16
        COMPUTE NA = (C-ARGS + 1) / 17
    END-IF
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
        PERFORM VARYING J FROM 0 BY 1 UNTIL J > 7
            COMPUTE POS = 17 * (I - 1) + 2 * J + 1
            MOVE F-ARGS(POS:1) TO HCH
            PERFORM HEX-VALUE
            MOVE NIB TO HI
            MOVE F-ARGS(POS + 1:1) TO HCH
            PERFORM HEX-VALUE
            COMPUTE BYTEV = HI * 16 + NIB
            MOVE FUNCTION CHAR(BYTEV + 1) TO ARG-X(I)(8 - J:1)
        END-PERFORM
    END-PERFORM.

DECODE-WANT.
    MOVE 0 TO NW
    IF C-WANT >= 16
        COMPUTE NW = (C-WANT + 1) / 17
    END-IF
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
        PERFORM VARYING J FROM 0 BY 1 UNTIL J > 7
            COMPUTE POS = 17 * (I - 1) + 2 * J + 1
            MOVE F-WANT(POS:1) TO HCH
            PERFORM HEX-VALUE
            MOVE NIB TO HI
            MOVE F-WANT(POS + 1:1) TO HCH
            PERFORM HEX-VALUE
            COMPUTE BYTEV = HI * 16 + NIB
            MOVE FUNCTION CHAR(BYTEV + 1) TO WANT-X(I)(8 - J:1)
        END-PERFORM
    END-PERFORM.

COMPARE-RESULT.
    COMPUTE KIND = FUNCTION MOD(RC, 256)
    MOVE "Y" TO SAME-FLAG
    MOVE RM-DETAIL-FIELD TO GOT-FIELD
    INSPECT GOT-FIELD REPLACING ALL LOW-VALUE BY SPACE
    IF KIND NOT = WANT-STATUS
        MOVE "N" TO SAME-FLAG
    ELSE
        IF WANT-STATUS NOT = 0
            IF GOT-FIELD NOT = F-FIELD
                MOVE "N" TO SAME-FLAG
            END-IF
        ELSE
            IF OUT-N NOT = NW
                MOVE "N" TO SAME-FLAG
            ELSE
                PERFORM VARYING I FROM 1 BY 1 UNTIL I > NW
                    IF F-KIND = "f32"
                        MOVE WANT-D(I) TO WANT-F(I)
                        IF OUT-FX(I) NOT = WANT-FX(I)
                            MOVE "N" TO SAME-FLAG
                        END-IF
                    ELSE
                        IF OUT-X(I) NOT = WANT-X(I)
                            MOVE "N" TO SAME-FLAG
                        END-IF
                    END-IF
                END-PERFORM
            END-IF
        END-IF
    END-IF
    IF SAME-FLAG = "N"
        ADD 1 TO FAILURES
        IF FAILURES <= 10
            DISPLAY F-KIND " " FUNCTION TRIM(F-ROUTINE) " " FUNCTION TRIM(F-CASE)
                ": status " KIND " want " WANT-STATUS " field " GOT-FIELD
        END-IF
    END-IF.

RUN-F64.
    EVALUATE FUNCTION TRIM(F-ROUTINE)
    WHEN "chebyshev_points_first"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_chebyshev_points_first" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "chebyshev_points_second"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_chebyshev_points_second" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_weights_first"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_barycentric_weights_first" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_weights_second"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_barycentric_weights_second" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "clenshaw_curtis_weights"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_clenshaw_curtis_weights" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "fejer_weights"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_fejer_weights" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_to_coeffs"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_values_to_coeffs" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_coeffs_to_values" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_first_to_coeffs"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_values_first_to_coeffs" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_first"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_coeffs_to_values_first" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_from_monomial"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_series_from_monomial" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_multiply_x"
        MOVE NA TO LA
        COMPUTE LO = NA + 1
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_series_multiply_x" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(2)
        CALL "rm_cheb_eval_series" USING BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_eval"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(2)
        CALL "rm_cheb_barycentric_eval" USING BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_eval_first"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(2)
        CALL "rm_cheb_barycentric_eval_first" USING BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_derivative"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(2)
        CALL "rm_cheb_barycentric_derivative" USING BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_derivative_first"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(2)
        CALL "rm_cheb_barycentric_derivative_first" USING BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series_on"
        COMPUTE LA = NA - 3
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(4)
        CALL "rm_cheb_eval_series_on" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(3) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "derivative_at"
        COMPUTE LA = NA - 3
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(4)
        CALL "rm_cheb_derivative_at" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(3) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "derivative"
        COMPUTE LA = NA - 2
        MOVE LA TO LO
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(3)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_derivative" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "integral"
        COMPUTE LA = NA - 2
        COMPUTE LO = NA - 1
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(3)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_integral" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "definite_integral"
        COMPUTE LA = NA - 2
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(3)
        CALL "rm_cheb_definite_integral" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "derivative_n"
        COMPUTE LA = NA - 3
        MOVE LA TO LO
        MOVE LO TO OUT-N
        COMPUTE MM ROUNDED = ARG-D(3)
        SET P1 TO ADDRESS OF ARG-D(4)
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_derivative_n" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA BY VALUE MM
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "integral_between"
        COMPUTE LA = NA - 4
        MOVE 1 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(5)
        CALL "rm_cheb_integral_between" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE P1 BY VALUE LA
            BY VALUE ARG-D(3) BY VALUE ARG-D(4) BY REFERENCE OUT-D(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_add"
        COMPUTE NN ROUNDED = ARG-D(1)
        MOVE NN TO LA
        COMPUTE LB = NA - 1 - NN
        COMPUTE LO = FUNCTION MAX(LA, LB)
        MOVE LO TO OUT-N
        COMPUTE POS = NN + 2
        SET P1 TO ADDRESS OF ARG-D(2)
        SET P2 TO ADDRESS OF ARG-D(POS)
        SET P3 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_series_add" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LB
            BY VALUE P3 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_multiply"
        COMPUTE LO ROUNDED = ARG-D(1)
        COMPUTE NN ROUNDED = ARG-D(2)
        MOVE LO TO OUT-N
        COMPUTE LW = 2 * LO
        IF LO > 20000 OR LW > 70000 OR LO < 0
            MOVE 0 TO RC
            MOVE "N" TO RAN
            EXIT PARAGRAPH
        END-IF
        MOVE NN TO LA
        COMPUTE LB = NA - 2 - NN
        COMPUTE POS = NN + 3
        IF F-ROUTINE = "series_multiply"
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            CALL "rm_cheb_series_multiply" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        ELSE
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            SET P4 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_series_multiply" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY VALUE P4 BY VALUE LW
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        END-IF
    WHEN "series_quotient"
        COMPUTE LO ROUNDED = ARG-D(1)
        COMPUTE NN ROUNDED = ARG-D(2)
        MOVE LO TO OUT-N
        COMPUTE LW = 2 * LO
        IF LO > 20000 OR LW > 70000 OR LO < 0
            MOVE 0 TO RC
            MOVE "N" TO RAN
            EXIT PARAGRAPH
        END-IF
        MOVE NN TO LA
        COMPUTE LB = NA - 2 - NN
        COMPUTE POS = NN + 3
        IF F-ROUTINE = "series_multiply"
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            CALL "rm_cheb_series_quotient" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        ELSE
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            SET P4 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_series_quotient" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY VALUE P4 BY VALUE LW
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        END-IF
    WHEN "series_compose"
        COMPUTE LO ROUNDED = ARG-D(1)
        COMPUTE NN ROUNDED = ARG-D(2)
        MOVE LO TO OUT-N
        COMPUTE LW = 2 * LO
        IF LO > 20000 OR LW > 70000 OR LO < 0
            MOVE 0 TO RC
            MOVE "N" TO RAN
            EXIT PARAGRAPH
        END-IF
        MOVE NN TO LA
        COMPUTE LB = NA - 2 - NN
        COMPUTE POS = NN + 3
        IF F-ROUTINE = "series_multiply"
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            CALL "rm_cheb_series_compose" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        ELSE
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF ARG-D(POS)
            SET P3 TO ADDRESS OF OUT-D(1)
            SET P4 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_series_compose" USING BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LB
                BY VALUE P3 BY VALUE LO
                BY VALUE P4 BY VALUE LW
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        END-IF
    WHEN "series_to_monomial"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        COMPUTE LW = 2 * NA
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF WORK-D(1)
        CALL "rm_cheb_series_to_monomial" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "hessenberg_eigenvalues"
        COMPUTE NN ROUNDED = ARG-D(1)
        COMPUTE LA = NA - 1
        PERFORM VARYING I FROM 1 BY 1 UNTIL I > LA
            COMPUTE POS = I + 1
            MOVE ARG-X(POS) TO H-X(I)
        END-PERFORM
        IF NN < 0 OR NN > 2000
            MOVE "N" TO RAN
            EXIT PARAGRAPH
        END-IF
        COMPUTE OUT-N = 2 * NN
        COMPUTE POS = NN + 1
        *> DUMMY fills the sixth integer register: the C ABI puts the whole im slice on the stack.
        SET P1 TO ADDRESS OF H-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF OUT-D(POS)
        CALL "rm_cheb_hessenberg_eigenvalues" USING BY VALUE P1 BY VALUE LA BY VALUE NN
            BY VALUE P2 BY VALUE NN BY VALUE DUMMY
            BY VALUE P3 BY VALUE NN
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "roots"
        COMPUTE LA = NA - 2
        COMPUTE DD = FUNCTION MIN(FUNCTION MAX(LA - 1, 0), 256)
        IF F-ROUTINE = "roots"
            COMPUTE LO = FUNCTION MAX(DD, 1)
            COMPUTE LW = FUNCTION MAX(DD * DD + 2 * DD, 1)
            MOVE 0 TO CNT
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF OUT-D(1)
            SET P3 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_roots" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LO
                BY VALUE P3 BY VALUE LW
                BY REFERENCE CNT
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
            MOVE CNT TO OUT-N
        ELSE
            MOVE 4 TO LO
            MOVE 4 TO OUT-N
            COMPUTE LW = FUNCTION MAX(LA + DD * DD + 2 * DD, 1)
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF OUT-D(1)
            SET P3 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_roots" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LO
                BY VALUE P3 BY VALUE LW
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        END-IF
    WHEN "series_extrema"
        COMPUTE LA = NA - 2
        COMPUTE DD = FUNCTION MIN(FUNCTION MAX(LA - 1, 0), 256)
        IF F-ROUTINE = "roots"
            COMPUTE LO = FUNCTION MAX(DD, 1)
            COMPUTE LW = FUNCTION MAX(DD * DD + 2 * DD, 1)
            MOVE 0 TO CNT
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF OUT-D(1)
            SET P3 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_series_extrema" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LO
                BY VALUE P3 BY VALUE LW
                BY REFERENCE CNT
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
            MOVE CNT TO OUT-N
        ELSE
            MOVE 4 TO LO
            MOVE 4 TO OUT-N
            COMPUTE LW = FUNCTION MAX(LA + DD * DD + 2 * DD, 1)
            SET P1 TO ADDRESS OF ARG-D(3)
            SET P2 TO ADDRESS OF OUT-D(1)
            SET P3 TO ADDRESS OF WORK-D(1)
            CALL "rm_cheb_series_extrema" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                BY VALUE P1 BY VALUE LA
                BY VALUE P2 BY VALUE LO
                BY VALUE P3 BY VALUE LW
                BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        END-IF
    WHEN "values_to_coeffs_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF WORK-D(1)
        CALL "rm_cheb_values_to_coeffs_fast" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_first_to_coeffs_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF WORK-D(1)
        CALL "rm_cheb_values_first_to_coeffs_fast" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF WORK-D(1)
        CALL "rm_cheb_coeffs_to_values_fast" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_first_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-D(1)
        SET P2 TO ADDRESS OF OUT-D(1)
        SET P3 TO ADDRESS OF WORK-D(1)
        CALL "rm_cheb_coeffs_to_values_first_fast" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "fast_work_len"
        MOVE ARG-D(1) TO LA
        MOVE 1 TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len" USING BY VALUE LA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO OUT-D(1)
    WHEN "values_to_coeffs_u"
        COMPUTE LA ROUNDED = ARG-D(1)
        MOVE LA TO LO
        COMPUTE OUT-N = 2 * LA
        SET P1 TO ADDRESS OF ARG-D(2)
        SET P2 TO ADDRESS OF ARG-D(LA + 2)
        SET P3 TO ADDRESS OF OUT-D(1)
        SET P4 TO ADDRESS OF OUT-D(LA + 1)
        CALL "rm_cheb_values_to_coeffs_u" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE P3 BY VALUE LO
            BY VALUE P4 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_u"
        COMPUTE LA ROUNDED = ARG-D(1)
        MOVE LA TO LO
        COMPUTE OUT-N = 2 * LA
        SET P1 TO ADDRESS OF ARG-D(2)
        SET P2 TO ADDRESS OF ARG-D(LA + 2)
        SET P3 TO ADDRESS OF OUT-D(1)
        SET P4 TO ADDRESS OF OUT-D(LA + 1)
        CALL "rm_cheb_coeffs_to_values_u" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE P3 BY VALUE LO
            BY VALUE P4 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series_u"
        COMPUTE LA ROUNDED = ARG-D(2)
        MOVE 2 TO OUT-N
        SET P1 TO ADDRESS OF ARG-D(3)
        SET P2 TO ADDRESS OF ARG-D(LA + 3)
        CALL "rm_cheb_eval_series_u" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE ARG-D(1) BY REFERENCE OUT-D(1) BY REFERENCE OUT-D(2)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "amplitude_phase"
        MOVE 4 TO LO
        MOVE 4 TO OUT-N
        SET P2 TO ADDRESS OF OUT-D(1)
        CALL "rm_cheb_amplitude_phase" USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
            BY VALUE ARG-D(3) BY VALUE ARG-D(4)
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN OTHER
        MOVE "N" TO RAN
    END-EVALUATE.

RUN-F32.
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > NA
        MOVE ARG-D(I) TO ARG-F(I)
    END-PERFORM
    EVALUATE FUNCTION TRIM(F-ROUTINE)
    WHEN "chebyshev_points_first"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_chebyshev_points_first_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "chebyshev_points_second"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_chebyshev_points_second_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_weights_first"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_barycentric_weights_first_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_weights_second"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_barycentric_weights_second_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "clenshaw_curtis_weights"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_clenshaw_curtis_weights_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "fejer_weights"
        COMPUTE LO ROUNDED = ARG-D(1)
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_fejer_weights_f32" USING BY VALUE P1 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_to_coeffs"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_values_to_coeffs_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_coeffs_to_values_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_first_to_coeffs"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_values_first_to_coeffs_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_first"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_coeffs_to_values_first_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_from_monomial"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_series_from_monomial_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "series_multiply_x"
        MOVE NA TO LA
        COMPUTE LO = NA + 1
        MOVE LO TO OUT-N
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_series_multiply_x_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(2)
        CALL "rm_cheb_eval_series_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_eval"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(2)
        CALL "rm_cheb_barycentric_eval_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_eval_first"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(2)
        CALL "rm_cheb_barycentric_eval_first_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_derivative"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(2)
        CALL "rm_cheb_barycentric_derivative_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "barycentric_derivative_first"
        COMPUTE LA = NA - 1
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(2)
        CALL "rm_cheb_barycentric_derivative_first_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series_on"
        COMPUTE LA = NA - 3
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-IV32-A
        MOVE ARG-F(2) TO RM-IV32-B
        MOVE ARG-F(3) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(4)
        CALL "rm_cheb_eval_series_on_f32" USING BY VALUE RM-IV32-PACKED
            BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "derivative_at"
        COMPUTE LA = NA - 3
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-IV32-A
        MOVE ARG-F(2) TO RM-IV32-B
        MOVE ARG-F(3) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(4)
        CALL "rm_cheb_derivative_at_f32" USING BY VALUE RM-IV32-PACKED
            BY VALUE P1 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "derivative"
        COMPUTE LA = NA - 2
        MOVE LA TO LO
        MOVE LO TO OUT-N
        MOVE ARG-F(1) TO RM-IV32-A
        MOVE ARG-F(2) TO RM-IV32-B
        MOVE ARG-F(3) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(3)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_derivative_f32" USING BY VALUE RM-IV32-PACKED
            BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "integral"
        COMPUTE LA = NA - 2
        COMPUTE LO = NA - 1
        MOVE LO TO OUT-N
        MOVE ARG-F(1) TO RM-IV32-A
        MOVE ARG-F(2) TO RM-IV32-B
        MOVE ARG-F(3) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(3)
        SET P2 TO ADDRESS OF OUT-F(1)
        CALL "rm_cheb_integral_f32" USING BY VALUE RM-IV32-PACKED
            BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "definite_integral"
        COMPUTE LA = NA - 2
        MOVE 1 TO OUT-N
        MOVE ARG-F(1) TO RM-IV32-A
        MOVE ARG-F(2) TO RM-IV32-B
        MOVE ARG-F(3) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(3)
        CALL "rm_cheb_definite_integral_f32" USING BY VALUE RM-IV32-PACKED
            BY VALUE P1 BY VALUE LA
            BY REFERENCE OUT-F(1)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_to_coeffs_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len_f32" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        SET P3 TO ADDRESS OF WORK-FD(1)
        CALL "rm_cheb_values_to_coeffs_fast_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "values_first_to_coeffs_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len_f32" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        SET P3 TO ADDRESS OF WORK-FD(1)
        CALL "rm_cheb_values_first_to_coeffs_fast_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len_f32" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        SET P3 TO ADDRESS OF WORK-FD(1)
        CALL "rm_cheb_coeffs_to_values_fast_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_first_fast"
        MOVE NA TO LA
        MOVE NA TO LO
        MOVE NA TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len_f32" USING BY VALUE NA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO LW
        SET P1 TO ADDRESS OF ARG-F(1)
        SET P2 TO ADDRESS OF OUT-F(1)
        SET P3 TO ADDRESS OF WORK-FD(1)
        CALL "rm_cheb_coeffs_to_values_first_fast_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LO
            BY VALUE P3 BY VALUE LW
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "fast_work_len"
        MOVE ARG-F(1) TO LA
        MOVE 1 TO OUT-N
        MOVE 0 TO CNT
        CALL "rm_cheb_fast_work_len_f32" USING BY VALUE LA BY REFERENCE CNT
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
        MOVE CNT TO OUT-F(1)
    WHEN "values_to_coeffs_u"
        COMPUTE LA ROUNDED = ARG-D(1)
        MOVE LA TO LO
        COMPUTE OUT-N = 2 * LA
        SET P1 TO ADDRESS OF ARG-F(2)
        SET P2 TO ADDRESS OF ARG-F(LA + 2)
        SET P3 TO ADDRESS OF OUT-F(1)
        SET P4 TO ADDRESS OF OUT-F(LA + 1)
        CALL "rm_cheb_values_to_coeffs_u_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE P3 BY VALUE LO
            BY VALUE P4 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "coeffs_to_values_u"
        COMPUTE LA ROUNDED = ARG-D(1)
        MOVE LA TO LO
        COMPUTE OUT-N = 2 * LA
        SET P1 TO ADDRESS OF ARG-F(2)
        SET P2 TO ADDRESS OF ARG-F(LA + 2)
        SET P3 TO ADDRESS OF OUT-F(1)
        SET P4 TO ADDRESS OF OUT-F(LA + 1)
        CALL "rm_cheb_coeffs_to_values_u_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE P3 BY VALUE LO
            BY VALUE P4 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "eval_series_u"
        COMPUTE LA ROUNDED = ARG-D(2)
        MOVE 2 TO OUT-N
        MOVE ARG-F(1) TO RM-F32-VALUE
        SET P1 TO ADDRESS OF ARG-F(3)
        SET P2 TO ADDRESS OF ARG-F(LA + 3)
        CALL "rm_cheb_eval_series_u_f32" USING BY VALUE P1 BY VALUE LA
            BY VALUE P2 BY VALUE LA
            BY VALUE RM-F32-PACKED BY REFERENCE OUT-F(1) BY REFERENCE OUT-F(2)
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN "amplitude_phase"
        MOVE 4 TO LO
        MOVE 4 TO OUT-N
        SET P2 TO ADDRESS OF OUT-F(1)
        MOVE ARG-F(1) TO AP-V1
        MOVE ARG-F(2) TO AP-V2
        MOVE ARG-F(3) TO AP-V3
        MOVE ARG-F(4) TO AP-V4
        CALL "rm_cheb_amplitude_phase_f32" USING BY VALUE AP-P1 BY VALUE AP-P2
            BY VALUE AP-P3 BY VALUE AP-P4
            BY VALUE P2 BY VALUE LO
            BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    WHEN OTHER
        MOVE "N" TO RAN
    END-EVALUATE.

END PROGRAM replay.
