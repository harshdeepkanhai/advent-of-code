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
C     MAIN PROGRAM (GATE 1 VERSION)
      DOUBLE PRECISION TDIST
      INTEGER N, M, NROOM, NAMES, TMPL, DOORS
      LOGICAL WALK
      COMMON /SCHEM/ TDIST(4,4,64), N, M, NROOM, NAMES(64),
     1               TMPL(25,25,64), WALK(25,25,64), DOORS(2,4,64)
      CALL READSC
      WRITE (6, 100) N, M, NROOM
      STOP
  100 FORMAT (10H TEMPLATE ,I3,6H TILE ,I3,7H ROOMS ,I3)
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