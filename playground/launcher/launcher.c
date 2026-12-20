/* Run Launcher: starts the program on the disk "Run", for the docs site's Run buttons.

   It goes where the System starts programs by itself: Startup Items (System 7 and later)
   or, before System 7, the boot blocks' startup application. It waits up to 30 seconds
   for a volume named "Run" (the emulator mounts the compile server's disk), finds the
   first application in that volume's top folder, makes the volume the default one and
   starts the program with the classic _Launch call, which ends the launcher. Every
   System from 1.1 to Mac OS 9 has that call, and on a Power Macintosh this 68k code
   runs in the system's emulator.

   Build: sh build.sh (clang-retro's clang and the Mac SDK). */
#include <Quickdraw.h>
#include <Fonts.h>
#include <Windows.h>
#include <Menus.h>
#include <TextEdit.h>
#include <Dialogs.h>
#include <Events.h>
#include <Files.h>
#include <Processes.h>
#include <SegLoad.h>
#include <OSUtils.h>

QDGlobals qd;

static const unsigned char kVolume[] = "\pRun";
static const long kWaitTicks = 30 * 60;

static int SameName(const unsigned char *a, const unsigned char *b) {
  if (a[0] != b[0]) return 0;
  for (int i = 1; i <= a[0]; i++) {
    unsigned char x = a[i], y = b[i];
    if (x >= 'a' && x <= 'z') x -= 32;
    if (y >= 'a' && y <= 'z') y -= 32;
    if (x != y) return 0;
  }
  return 1;
}

/* The reference number of the mounted volume "Run", or 0. PBGetVInfo, so MFS too. */
static short FindVolume(void) {
  for (short index = 1; ; index++) {
    ParamBlockRec pb;
    Str255 name;
    for (unsigned i = 0; i < sizeof pb; i++) ((char *)&pb)[i] = 0;
    pb.volumeParam.ioNamePtr = name;
    pb.volumeParam.ioVolIndex = index;
    if (PBGetVInfoSync(&pb) != noErr) return 0;
    if (SameName(name, kVolume)) return pb.volumeParam.ioVRefNum;
  }
}

/* The first application in the volume's top folder; false when there is none. */
static int FindApplication(short vRefNum, Str255 name) {
  for (short index = 1; ; index++) {
    ParamBlockRec pb;
    for (unsigned i = 0; i < sizeof pb; i++) ((char *)&pb)[i] = 0;
    pb.fileParam.ioNamePtr = name;
    pb.fileParam.ioVRefNum = vRefNum;
    pb.fileParam.ioFDirIndex = index;
    if (PBGetFInfoSync(&pb) != noErr) return 0;
    if (pb.fileParam.ioFlFndrInfo.fdType == 'APPL') return 1;
  }
}

int main(void) {
  InitGraf(&qd.thePort);
  InitFonts();
  InitWindows();
  InitMenus();
  TEInit();
  InitDialogs(nil);
  InitCursor();

  long until = TickCount() + kWaitTicks;
  short vRefNum = 0;
  Str255 app;
  /* The emulator may mount the disk after the System has started us: ask the Event
     Manager for events meanwhile, which also mounts a disk that was just inserted. */
  while (!(vRefNum = FindVolume()) || !FindApplication(vRefNum, app)) {
    if (TickCount() > until) {
      SysBeep(10);
      ExitToShell();
    }
    EventRecord event;
    GetNextEvent(everyEvent, &event);
    SystemTask();
  }

  SetVol(nil, vRefNum);
  /* The short form of _Launch: the file name and a zero word; launchBlockID is not
     extendedBlock, so System 7's Process Manager also takes it this way. */
  LaunchParamBlockRec launch;
  for (unsigned i = 0; i < sizeof launch; i++) ((char *)&launch)[i] = 0;
  launch.reserved1 = (long)app;
  LaunchApplication(&launch);
  ExitToShell();          /* only when the launch failed */
  return 0;
}
