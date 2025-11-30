/**
 * wrapper.h - Master include file for Mac Toolbox FFI bindings
 *
 * MacHeadersCompat.h is automatically included by the custom clang driver
 * when targeting powerpc-apple-classic.
 */

/* Core types - foundation for all other headers */
#include <MacTypes.h>

/* OS Utilities - Delay, TickCount, etc. */
#include <OSUtils.h>

/* Sound Manager - SysBeep, etc. */
#include <Sound.h>

/* Process Manager - ExitToShell */
#include <Processes.h>

/* Memory Manager - NewPtr, DisposePtr, etc. */
#include <MacMemory.h>

/* QuickDraw - Graphics primitives */
#include <Quickdraw.h>
