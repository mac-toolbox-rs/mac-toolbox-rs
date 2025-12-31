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

/* Window Manager - Window creation and management */
#include <MacWindows.h>

/* Font Manager - Font selection and text sizing */
#include <Fonts.h>

/* Menu Manager - Menu creation and management */
#include <Menus.h>

/* Dialog Manager - Dialog and alert handling */
#include <Dialogs.h>

/* TextEdit - Text editing support */
#include <TextEdit.h>

/* Event Manager - User input and events */
#include <Events.h>

/* Gestalt - System environment checking */
#include <Gestalt.h>

/* Tool Utilities - Random, etc. */
#include <ToolUtils.h>

/* Text Utilities - GetIndString, etc. */
#include <TextUtils.h>

/* Open Transport - Network communication */
#include <OpenTransport.h>
#include <OpenTransportProviders.h>
