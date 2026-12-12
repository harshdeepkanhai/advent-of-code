C     ADVENT OF CODE 2026, DAY 12: UNFATHOMABLE WORKSHOP.
C     WRITTEN IN FORTRAN 66 STYLE: FIXED FORM, HOLLERITH TEXT,
C     LOGICAL IF AND GO TO, COMMON BLOCKS, NO DYNAMIC MEMORY.
C
C     INPUT IS READ FROM UNIT 5 (STANDARD INPUT):
C         ./DAY12 < INPUT.TXT
C
C     LIMITS (FIXED AT COMPILE TIME):
C         TEMPLATE AND TILE SIZE  .LE. 25
C         ROOM TYPES              .LE. 64
C
C     MAIN PROGRAM (GATE 2 VERSION)
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER ITOP, ICHT, FINDRM
      DATA ICHT /1HT/
      CALL READSC
      CALL TILES
      ITOP = FINDRM(ICHT)
      WRITE (6, 100) N, M, NROOM
      WRITE (6, 110) TDIST(4, 2, ITOP)
      STOP
  100 FORMAT (10H TEMPLATE ,I3,6H TILE ,I3,7H ROOMS ,I3)
  110 FORMAT (17H T WEST TO EAST: ,F5.0)
      END

C
C     ------------------------------------------------------------
C     LENTRM: LENGTH OF A LINE WITHOUT TRAILING BLANKS.
C     ------------------------------------------------------------
      INTEGER FUNCTION LENTRM(LINE)
      INTEGER LINE(80), IBLANK
      DATA IBLANK /1H /
      LENTRM = 80
   10 IF (LINE(LENTRM) .NE. IBLANK) RETURN
      LENTRM = LENTRM - 1
      IF (LENTRM .GT. 0) GO TO 10
      RETURN
      END
C
C     ------------------------------------------------------------
C     NXTLIN: READS THE NEXT NON-BLANK LINE, ONE CHARACTER PER
C     INTEGER. SETS IEOF = 1 AT END OF INPUT.
C     ------------------------------------------------------------
      SUBROUTINE NXTLIN(LINE, L, IEOF)
      INTEGER LINE(80), L, IEOF, LENTRM
      IEOF = 0
   10 READ (5, 100, END=20) LINE
      L = LENTRM(LINE)
      IF (L .EQ. 0) GO TO 10
      RETURN
   20 IEOF = 1
      L = 0
      RETURN
  100 FORMAT (80A1)
      END
C
C     ------------------------------------------------------------
C     ISHDR: TRUE IF THE LINE STARTS WITH  ROOM "
C     ------------------------------------------------------------
      LOGICAL FUNCTION ISHDR(LINE)
      INTEGER LINE(80), HDR(6), I
      DATA HDR /1HR, 1Ho, 1Ho, 1Hm, 1H , 1H"/
      ISHDR = .FALSE.
      DO 10 I = 1, 6
      IF (LINE(I) .NE. HDR(I)) RETURN
   10 CONTINUE
      ISHDR = .TRUE.
      RETURN
      END
C
C     ------------------------------------------------------------
C     FINDRM: ROOM NUMBER OF A ROOM NAME (HOLLERITH CHARACTER).
C     ------------------------------------------------------------
      INTEGER FUNCTION FINDRM(NAME)
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER NAME, K
      DO 10 K = 1, NROOM
      FINDRM = K
      IF (NAMES(K) .EQ. NAME) RETURN
   10 CONTINUE
      WRITE (6, 100)
      STOP 2
  100 FORMAT (25H UNKNOWN ROOM IN TEMPLATE)
      END
C
C     ------------------------------------------------------------
C     READSC: READS EVERY  ROOM "X":  SECTION. EACH HAS A TEMPLATE
C     (N ROWS OF ROOM NAMES) AND A TILE (M ROWS OF # AND .).
C     AFTERWARDS TEMPLATE NAMES ARE REPLACED BY ROOM NUMBERS.
C     ------------------------------------------------------------
      SUBROUTINE READSC
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER LINE(80), L, IEOF, I, J, K, IDOT, FINDRM
      LOGICAL ISHDR
      DATA IDOT /1H./
      N = 0
      M = 0
      NROOM = 0
C     LOOK FOR THE NEXT HEADER
   10 CALL NXTLIN(LINE, L, IEOF)
      IF (IEOF .EQ. 1) GO TO 50
      IF (.NOT. ISHDR(LINE)) GO TO 10
      NROOM = NROOM + 1
      NAMES(NROOM) = LINE(7)
C     TEMPLATE ROWS
      I = 0
   20 CALL NXTLIN(LINE, L, IEOF)
      IF (N .EQ. 0) N = L
      I = I + 1
      DO 25 J = 1, N
      TMPL(I, J, NROOM) = LINE(J)
   25 CONTINUE
      IF (I .LT. N) GO TO 20
C     TILE ROWS
      I = 0
   30 CALL NXTLIN(LINE, L, IEOF)
      IF (M .EQ. 0) M = L
      I = I + 1
      DO 35 J = 1, M
      WALK(I, J, NROOM) = LINE(J) .EQ. IDOT
   35 CONTINUE
      IF (I .LT. M) GO TO 30
      GO TO 10
C     REPLACE NAMES BY ROOM NUMBERS
   50 DO 60 K = 1, NROOM
      DO 60 I = 1, N
      DO 60 J = 1, N
      TMPL(I, J, K) = FINDRM(TMPL(I, J, K))
   60 CONTINUE
      RETURN
      END

C     ------------------------------------------------------------
C     FDOOR: FINDS THE SINGLE OPENING ON SIDE S OF TILE K.
C     SIDES: 1 NORTH, 2 EAST, 3 SOUTH, 4 WEST. CORNERS EXCLUDED.
C     ------------------------------------------------------------
      SUBROUTINE FDOOR(K, S)
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER K, S, I, R, C, FOUND, MM1
      FOUND = 0
      MM1 = M - 1
      DO 10 I = 2, MM1
      R = I
      C = I
      IF (S .EQ. 1) R = 1
      IF (S .EQ. 2) C = M
      IF (S .EQ. 3) R = M
      IF (S .EQ. 4) C = 1
      IF (.NOT. WALK(R, C, K)) GO TO 10
      FOUND = FOUND + 1
      DOORS(1, S, K) = R
      DOORS(2, S, K) = C
   10 CONTINUE
      IF (FOUND .EQ. 1) RETURN
      WRITE (6, 100)
      STOP 3
  100 FORMAT (18H BAD TILE OPENINGS)
      END
C
C     ------------------------------------------------------------
C     TBFS: STEPS FROM (R0,C0) TO EVERY FLOOR CELL OF TILE K,
C     -1 WHERE UNREACHABLE. BREADTH-FIRST SEARCH WITH A QUEUE.
C     ------------------------------------------------------------
      SUBROUTINE TBFS(K, R0, C0, STEPS)
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER K, R0, C0, STEPS(25,25)
      INTEGER QR(625), QC(625), HEAD, TAIL, R, C, D, NR, NC, I, J
      INTEGER DR(4), DC(4)
      DATA DR /-1, 0, 1, 0/, DC /0, 1, 0, -1/
      DO 10 I = 1, 25
      DO 10 J = 1, 25
      STEPS(I, J) = -1
   10 CONTINUE
      STEPS(R0, C0) = 0
      HEAD = 1
      TAIL = 1
      QR(1) = R0
      QC(1) = C0
   20 IF (HEAD .GT. TAIL) RETURN
      R = QR(HEAD)
      C = QC(HEAD)
      HEAD = HEAD + 1
      DO 30 D = 1, 4
      NR = R + DR(D)
      NC = C + DC(D)
      IF (NR .LT. 1 .OR. NR .GT. M) GO TO 30
      IF (NC .LT. 1 .OR. NC .GT. M) GO TO 30
      IF (.NOT. WALK(NR, NC, K)) GO TO 30
      IF (STEPS(NR, NC) .GE. 0) GO TO 30
      STEPS(NR, NC) = STEPS(R, C) + 1
      TAIL = TAIL + 1
      QR(TAIL) = NR
      QC(TAIL) = NC
   30 CONTINUE
      GO TO 20
      END
C
C     ------------------------------------------------------------
C     TILES: DOORS OF EVERY TILE AND THE STEPS BETWEEN EACH PAIR
C     OF DOORS (1.0D30 MEANS UNREACHABLE).
C     ------------------------------------------------------------
      SUBROUTINE TILES
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      INTEGER K, A, B, S, STEPS(25,25), RB, CB
      DO 40 K = 1, NROOM
      DO 10 S = 1, 4
      CALL FDOOR(K, S)
   10 CONTINUE
      DO 30 A = 1, 4
      CALL TBFS(K, DOORS(1, A, K), DOORS(2, A, K), STEPS)
      DO 20 B = 1, 4
      RB = DOORS(1, B, K)
      CB = DOORS(2, B, K)
      TDIST(A, B, K) = 1.0D30
      IF (STEPS(RB, CB) .GE. 0) TDIST(A, B, K) = STEPS(RB, CB)
   20 CONTINUE
   30 CONTINUE
   40 CONTINUE
      RETURN
      END