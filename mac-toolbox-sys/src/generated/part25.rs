#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `putmsg`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_putmsg")] pub fn putmsg(fd: i32, ctlbuf: *const strbuf, databuf: *const strbuf, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `putpmsg`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_putpmsg")] pub fn putpmsg(fd: i32, ctlbuf: *const strbuf, databuf: *const strbuf, band: i32, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_asynchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_asynchronous")] pub fn stream_asynchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_blocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_blocking")] pub fn stream_blocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_close`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_close")] pub fn stream_close(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_installnotifier`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_installnotifier")] pub fn stream_installnotifier(fd: i32, proc: OTNotifyProcPtr, contextPtr: *mut c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_ioctl`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_ioctl")] pub fn stream_ioctl(fd: i32, cmd: UInt32, ...) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_isblocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_isblocking")] pub fn stream_isblocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_issynchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_issynchronous")] pub fn stream_issynchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_nonblocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_nonblocking")] pub fn stream_nonblocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_read`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_read")] pub fn stream_read(fd: i32, buf: *mut c_void, len: u32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_synchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_synchronous")] pub fn stream_synchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `stream_write`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_stream_write")] pub fn stream_write(fd: i32, buf: *mut c_void, len: u32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_accept`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_accept")] pub fn t_accept(fd: i32, resfd: i32, call: *mut t_call) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_asynchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_asynchronous")] pub fn t_asynchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_bind`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_bind")] pub fn t_bind(fd: i32, req: *mut t_bind, ret: *mut t_bind) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_blocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_blocking")] pub fn t_blocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_cancelreply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_cancelreply")] pub fn t_cancelreply(fd: i32, sequence: OTSequence) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_cancelrequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_cancelrequest")] pub fn t_cancelrequest(fd: i32, sequence: OTSequence) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_cancelsynchronouscalls`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_cancelsynchronouscalls")] pub fn t_cancelsynchronouscalls(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_cancelureply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_cancelureply")] pub fn t_cancelureply(fd: i32, sequence: OTSequence) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_cancelurequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_cancelurequest")] pub fn t_cancelurequest(fd: i32, sequence: OTSequence) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_connect`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_connect")] pub fn t_connect(fd: i32, sndcall: *mut t_call, rcvcall: *mut t_call) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_free`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_free")] pub fn t_free(ptr: *mut c_char, struct_type: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_getinfo`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_getinfo")] pub fn t_getinfo(fd: i32, info: *mut t_info) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_getprotaddr`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_getprotaddr")] pub fn t_getprotaddr(fd: i32, boundaddr: *mut t_bind, peeraddr: *mut t_bind) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_getstate`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_getstate")] pub fn t_getstate(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_installnotifier`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_installnotifier")] pub fn t_installnotifier(fd: i32, proc: OTNotifyProcPtr, contextPtr: *mut c_void) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_isnonblocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_isnonblocking")] pub fn t_isnonblocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_issynchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_issynchronous")] pub fn t_issynchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_listen`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_listen")] pub fn t_listen(fd: i32, call: *mut t_call) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_look`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_look")] pub fn t_look(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_nonblocking`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_nonblocking")] pub fn t_nonblocking(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_optmgmt`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_optmgmt")] pub fn t_optmgmt(fd: i32, req: *mut t_optmgmt, ret: *mut t_optmgmt) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcv`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcv")] pub fn t_rcv(fd: i32, buf: *mut c_char, nbytes: u32, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvconnect`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvconnect")] pub fn t_rcvconnect(fd: i32, call: *mut t_call) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvdis`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvdis")] pub fn t_rcvdis(fd: i32, discon: *mut t_discon) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvrel`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvrel")] pub fn t_rcvrel(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvreply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvreply")] pub fn t_rcvreply(fd: i32, rep: *mut t_reply, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvrequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvrequest")] pub fn t_rcvrequest(fd: i32, req: *mut t_request, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvudata`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvudata")] pub fn t_rcvudata(fd: i32, unitdata: *mut t_unitdata, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvuderr`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvuderr")] pub fn t_rcvuderr(fd: i32, uderr: *mut t_uderr) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvureply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvureply")] pub fn t_rcvureply(fd: i32, urep: *mut t_unitreply, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_rcvurequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_rcvurequest")] pub fn t_rcvurequest(fd: i32, ureq: *mut t_unitrequest, flags: *mut i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_removenotifier`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_removenotifier")] pub fn t_removenotifier(fd: i32);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_resolveaddr`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_resolveaddr")] pub fn t_resolveaddr(fd: i32, reqAddr: *mut t_bind, retAddr: *mut t_bind, timeout: OTTimeout) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_snd`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_snd")] pub fn t_snd(fd: i32, buf: *mut c_char, nbytes: u32, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_snddis`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_snddis")] pub fn t_snddis(fd: i32, call: *mut t_call) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndrel`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndrel")] pub fn t_sndrel(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndreply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndreply")] pub fn t_sndreply(fd: i32, rep: *mut t_reply, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndrequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndrequest")] pub fn t_sndrequest(fd: i32, req: *mut t_request, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndudata`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndudata")] pub fn t_sndudata(fd: i32, unitdata: *mut t_unitdata) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndureply`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndureply")] pub fn t_sndureply(fd: i32, urep: *mut t_unitreply, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sndurequest`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sndurequest")] pub fn t_sndurequest(fd: i32, ureq: *mut t_unitrequest, flags: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_sync`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_sync")] pub fn t_sync(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_synchronous`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_synchronous")] pub fn t_synchronous(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_unbind`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_unbind")] pub fn t_unbind(fd: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `t_usesyncidleevents`, from the SDK's `OpenTransportUNIX`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_t_usesyncidleevents")] pub fn t_usesyncidleevents(fd: i32, useEvents: i32) -> i32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetCardServicesInfo`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetCardServicesInfo")] pub fn PCCardGetCardServicesInfo(socketCount: *mut ItemCount, complianceLevel: *mut UInt32, version: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardRegisterClient`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardRegisterClient")] pub fn PCCardRegisterClient(deviceID: *const RegEntryID, interestingEvents: PCCardEventMask, clientCallback: PCCardEventHandler, clientParam: *mut c_void, clientID: *mut PCCardClientID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardDeRegisterClient`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardDeRegisterClient")] pub fn PCCardDeRegisterClient(clientID: PCCardClientID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardSetEventMask`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardSetEventMask")] pub fn PCCardSetEventMask(clientID: PCCardClientID, interestingEvents: PCCardEventMask) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetEventMask`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetEventMask")] pub fn PCCardGetEventMask(clientID: PCCardClientID, interestingEvents: *mut PCCardEventMask) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardRegisterTimer`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardRegisterTimer")] pub fn PCCardRegisterTimer(registeredClientID: PCCardClientID, lpNewTimerID: *mut PCCardTimerID, delay: i32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetStatus`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetStatus")] pub fn PCCardGetStatus(deviceID: *const RegEntryID, currentState: *mut UInt32, changedState: *mut UInt32, Vcc: *mut PCCardVoltage, Vpp: *mut PCCardVoltage) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardRequestWindow`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardRequestWindow")] pub fn PCCardRequestWindow(deviceID: *const RegEntryID, windowAttributes: PCCardWindowAttributes, windowBase: *mut LogicalAddress, windowSize: *mut ByteCount, windowSpeed: *mut PCCardAccessSpeed, windowOffset: *mut PCCardWindowOffset, windowID: *mut PCCardWindowID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardReleaseWindow`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardReleaseWindow")] pub fn PCCardReleaseWindow(windowID: PCCardWindowID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardModifyWindow`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardModifyWindow")] pub fn PCCardModifyWindow(windowID: PCCardWindowID, windowAttributes: PCCardWindowAttributes, windowSpeed: PCCardAccessSpeed, windowOffset: PCCardWindowOffset) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardRequestConfiguration`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardRequestConfiguration")] pub fn PCCardRequestConfiguration(deviceID: *const RegEntryID, configOptions: PCCardConfigOptions, ifType: PCCardInterfaceType, ifCustomType: PCCardCustomInterfaceID, vcc: PCCardVoltage, vpp: PCCardVoltage, configRegistersBase: LogicalAddress, configRegistersPresent: PCCardConfigPresentMask, configRegisterValues: *mut PCCardFunctionConfigReg) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardReleaseConfiguration`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardReleaseConfiguration")] pub fn PCCardReleaseConfiguration(deviceID: *const RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardModifyConfiguration`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardModifyConfiguration")] pub fn PCCardModifyConfiguration(deviceID: *const RegEntryID, configOptions: PCCardConfigOptions, vpp: PCCardVoltage) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardResetFunction`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardResetFunction")] pub fn PCCardResetFunction(deviceID: *const RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetFirstTuple`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetFirstTuple")] pub fn PCCardGetFirstTuple(deviceID: *const RegEntryID, desiredTuple: PCCardTupleKind, tupleIterator: PCCardTupleIterator, dataBuffer: *mut c_void, dataBufferSize: *mut UInt32, foundTuple: *mut PCCardTupleKind, foundTupleSize: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetNextTuple`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetNextTuple")] pub fn PCCardGetNextTuple(deviceID: *const RegEntryID, desiredTuple: PCCardTupleKind, tupleIterator: PCCardTupleIterator, dataBuffer: *mut c_void, dataBufferSize: *mut UInt32, foundTuple: *mut PCCardTupleKind, foundTupleSize: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardReadConfigurationRegister`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardReadConfigurationRegister")] pub fn PCCardReadConfigurationRegister(deviceID: *const RegEntryID, whichRegister: PCCardConfigRegisterIndex, offset: PCCardConfigRegisterOffset, value: *mut UInt8) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetCardInfo`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetCardInfo")] pub fn PCCardGetCardInfo(cardRef: *const RegEntryID, cardType: *mut PCCardDevType, cardSubType: *mut PCCardSubType, cardName: StringPtr, vendorName: StringPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardEject`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardEject")] pub fn PCCardEject(deviceID: *const RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardSetRingIndicate`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardSetRingIndicate")] pub fn PCCardSetRingIndicate(deviceRef: *const RegEntryID, setRingIndicate: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardEnableModemSound`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardEnableModemSound")] pub fn PCCardEnableModemSound(cardRef: *const RegEntryID, enableSound: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardEnableZoomedVideoSound`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardEnableZoomedVideoSound")] pub fn PCCardEnableZoomedVideoSound(cardRef: *const RegEntryID, enableSound: Boolean) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardSetPowerLevel`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardSetPowerLevel")] pub fn PCCardSetPowerLevel(cardRef: *const RegEntryID, powerLevel: PCCardPowerOptions) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetCardRefFromDeviceRef`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetCardRefFromDeviceRef")] pub fn PCCardGetCardRefFromDeviceRef(deviceRef: *const RegEntryID, cardRef: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetSocketAndDeviceFromDeviceRef`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetSocketAndDeviceFromDeviceRef")] pub fn PCCardGetSocketAndDeviceFromDeviceRef(deviceRef: *const RegEntryID, vSocket: *mut PCCardSocket, device: *mut UInt32) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetCardRef`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetCardRef")] pub fn PCCardGetCardRef(vSocket: PCCardSocket, cardRef: *mut RegEntryID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PCCardGetSocketRef`, from the SDK's `PCCard`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PCCardGetSocketRef")] pub fn PCCardGetSocketRef(vSocket: PCCardSocket, socketRef: *mut RegEntryID) -> OSStatus;
}

/// `ExpMgrConfigReadByte`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigReadByte(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigReadByte")] fn ExpMgrConfigReadByte(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt8) -> u32; }
    let __r = ExpMgrConfigReadByte(node, configAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrConfigReadWord`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigReadWord(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigReadWord")] fn ExpMgrConfigReadWord(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt16) -> u32; }
    let __r = ExpMgrConfigReadWord(node, configAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrConfigReadLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigReadLong(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigReadLong")] fn ExpMgrConfigReadLong(node: RegEntryIDPtr, configAddr: LogicalAddress, valuePtr: *mut UInt32) -> u32; }
    let __r = ExpMgrConfigReadLong(node, configAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrConfigWriteByte`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigWriteByte(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigWriteByte")] fn ExpMgrConfigWriteByte(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt8) -> u32; }
    let __r = ExpMgrConfigWriteByte(node, configAddr, value);
    __r as OSErr
}

/// `ExpMgrConfigWriteWord`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigWriteWord(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigWriteWord")] fn ExpMgrConfigWriteWord(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt16) -> u32; }
    let __r = ExpMgrConfigWriteWord(node, configAddr, value);
    __r as OSErr
}

/// `ExpMgrConfigWriteLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrConfigWriteLong(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrConfigWriteLong")] fn ExpMgrConfigWriteLong(node: RegEntryIDPtr, configAddr: LogicalAddress, value: UInt32) -> u32; }
    let __r = ExpMgrConfigWriteLong(node, configAddr, value);
    __r as OSErr
}

/// `EndianSwap16Bit`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn EndianSwap16Bit(data16: UInt16) -> UInt16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndianSwap16Bit")] fn EndianSwap16Bit(data16: UInt16) -> u32; }
    let __r = EndianSwap16Bit(data16);
    __r as UInt16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EndianSwap32Bit`, from the SDK's `PCI`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EndianSwap32Bit")] pub fn EndianSwap32Bit(data32: UInt32) -> UInt32;
}

/// `ExpMgrIOReadByte`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOReadByte(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOReadByte")] fn ExpMgrIOReadByte(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt8) -> u32; }
    let __r = ExpMgrIOReadByte(node, ioAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrIOReadLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOReadLong(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOReadLong")] fn ExpMgrIOReadLong(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt32) -> u32; }
    let __r = ExpMgrIOReadLong(node, ioAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrIOReadWord`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOReadWord(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOReadWord")] fn ExpMgrIOReadWord(node: RegEntryIDPtr, ioAddr: LogicalAddress, valuePtr: *mut UInt16) -> u32; }
    let __r = ExpMgrIOReadWord(node, ioAddr, valuePtr);
    __r as OSErr
}

/// `ExpMgrIOWriteByte`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOWriteByte(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOWriteByte")] fn ExpMgrIOWriteByte(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt8) -> u32; }
    let __r = ExpMgrIOWriteByte(node, ioAddr, value);
    __r as OSErr
}

/// `ExpMgrIOWriteLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOWriteLong(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOWriteLong")] fn ExpMgrIOWriteLong(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt32) -> u32; }
    let __r = ExpMgrIOWriteLong(node, ioAddr, value);
    __r as OSErr
}

/// `ExpMgrIOWriteWord`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrIOWriteWord(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrIOWriteWord")] fn ExpMgrIOWriteWord(node: RegEntryIDPtr, ioAddr: LogicalAddress, value: UInt16) -> u32; }
    let __r = ExpMgrIOWriteWord(node, ioAddr, value);
    __r as OSErr
}

/// `ExpMgrInterruptAcknowledgeReadByte`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrInterruptAcknowledgeReadByte(entry: RegEntryIDPtr, valuePtr: *mut UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrInterruptAcknowledgeReadByte")] fn ExpMgrInterruptAcknowledgeReadByte(entry: RegEntryIDPtr, valuePtr: *mut UInt8) -> u32; }
    let __r = ExpMgrInterruptAcknowledgeReadByte(entry, valuePtr);
    __r as OSErr
}

/// `ExpMgrInterruptAcknowledgeReadLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrInterruptAcknowledgeReadLong(entry: RegEntryIDPtr, valuePtr: *mut UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrInterruptAcknowledgeReadLong")] fn ExpMgrInterruptAcknowledgeReadLong(entry: RegEntryIDPtr, valuePtr: *mut UInt32) -> u32; }
    let __r = ExpMgrInterruptAcknowledgeReadLong(entry, valuePtr);
    __r as OSErr
}

/// `ExpMgrInterruptAcknowledgeReadWord`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrInterruptAcknowledgeReadWord(entry: RegEntryIDPtr, valuePtr: *mut UInt16) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrInterruptAcknowledgeReadWord")] fn ExpMgrInterruptAcknowledgeReadWord(entry: RegEntryIDPtr, valuePtr: *mut UInt16) -> u32; }
    let __r = ExpMgrInterruptAcknowledgeReadWord(entry, valuePtr);
    __r as OSErr
}

/// `ExpMgrSpecialCycleBroadcastLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrSpecialCycleBroadcastLong(value: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrSpecialCycleBroadcastLong")] fn ExpMgrSpecialCycleBroadcastLong(value: UInt32) -> u32; }
    let __r = ExpMgrSpecialCycleBroadcastLong(value);
    __r as OSErr
}

/// `ExpMgrSpecialCycleWriteLong`, from the SDK's `PCI`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ExpMgrSpecialCycleWriteLong(entry: RegEntryIDPtr, value: UInt32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ExpMgrSpecialCycleWriteLong")] fn ExpMgrSpecialCycleWriteLong(entry: RegEntryIDPtr, value: UInt32) -> u32; }
    let __r = ExpMgrSpecialCycleWriteLong(entry, value);
    __r as OSErr
}

/// `PEFExportedSymbolClass`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFExportedSymbolClass(classAndName: u32) -> u32 {
    extern "C" { fn __mtb_PEFExportedSymbolClass(_a0: u32) -> u32; }
    let __r = __mtb_PEFExportedSymbolClass(classAndName as u32);
    __r as u32
}

/// `PEFExportedSymbolNameOffset`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFExportedSymbolNameOffset(classAndName: u32) -> u32 {
    extern "C" { fn __mtb_PEFExportedSymbolNameOffset(_a0: u32) -> u32; }
    let __r = __mtb_PEFExportedSymbolNameOffset(classAndName as u32);
    __r as u32
}

/// `PEFComposeImportedSymbol`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFComposeImportedSymbol(cls: u32, nameOffset: u32) -> u32 {
    extern "C" { fn __mtb_PEFComposeImportedSymbol(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_PEFComposeImportedSymbol(cls as u32, nameOffset as u32);
    __r as u32
}

/// `PEFRelocComposeBySectC`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeBySectC(runLength: u16) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeBySectC(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeBySectC(runLength as u32);
    (__r as u16) as u16
}

/// `PEFRelocComposeBySectD`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeBySectD(runLength: u16) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeBySectD(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeBySectD(runLength as u32);
    (__r as u16) as u16
}

/// `PEFRelocComposeSetPosition_1st`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeSetPosition_1st(fullOffset: u32) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeSetPosition_1st(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeSetPosition_1st(fullOffset as u32);
    (__r as u16) as u16
}

/// `PEFRelocComposeSetPosition_2nd`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeSetPosition_2nd(fullOffset: u32) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeSetPosition_2nd(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeSetPosition_2nd(fullOffset as u32);
    (__r as u16) as u16
}

/// `PEFRelocComposeLgByImport_1st`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeLgByImport_1st(fullIndex: u32) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeLgByImport_1st(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeLgByImport_1st(fullIndex as u32);
    (__r as u16) as u16
}

/// `PEFRelocComposeLgByImport_2nd`, from the SDK's `PEFBinaryFormat`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn PEFRelocComposeLgByImport_2nd(fullIndex: u32) -> u16 {
    extern "C" { fn __mtb_PEFRelocComposeLgByImport_2nd(_a0: u32) -> u32; }
    let __r = __mtb_PEFRelocComposeLgByImport_2nd(fullIndex as u32);
    (__r as u16) as u16
}

/// `PPCInit`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCInit() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCInit")] fn PPCInit() -> u32; }
    let __r = PPCInit();
    __r as OSErr
}
/// `PPCInit`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCInit() -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA0DD",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCOpenSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCOpenSync(pb: PPCOpenPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCOpenSync")] fn PPCOpenSync(pb: PPCOpenPBPtr) -> u32; }
    let __r = PPCOpenSync(pb);
    __r as OSErr
}
/// `PPCOpenSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCOpenSync(pb: PPCOpenPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCOpenAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCOpenAsync(pb: PPCOpenPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCOpenAsync")] fn PPCOpenAsync(pb: PPCOpenPBPtr) -> u32; }
    let __r = PPCOpenAsync(pb);
    __r as OSErr
}
/// `PPCOpenAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCOpenAsync(pb: PPCOpenPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCStartSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCStartSync(pb: PPCStartPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCStartSync")] fn PPCStartSync(pb: PPCStartPBPtr) -> u32; }
    let __r = PPCStartSync(pb);
    __r as OSErr
}
/// `PPCStartSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCStartSync(pb: PPCStartPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCStartAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCStartAsync(pb: PPCStartPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCStartAsync")] fn PPCStartAsync(pb: PPCStartPBPtr) -> u32; }
    let __r = PPCStartAsync(pb);
    __r as OSErr
}
/// `PPCStartAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCStartAsync(pb: PPCStartPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCInformSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCInformSync(pb: PPCInformPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCInformSync")] fn PPCInformSync(pb: PPCInformPBPtr) -> u32; }
    let __r = PPCInformSync(pb);
    __r as OSErr
}
/// `PPCInformSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCInformSync(pb: PPCInformPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7003, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCInformAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCInformAsync(pb: PPCInformPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCInformAsync")] fn PPCInformAsync(pb: PPCInformPBPtr) -> u32; }
    let __r = PPCInformAsync(pb);
    __r as OSErr
}
/// `PPCInformAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCInformAsync(pb: PPCInformPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7003, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCAcceptSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCAcceptSync(pb: PPCAcceptPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCAcceptSync")] fn PPCAcceptSync(pb: PPCAcceptPBPtr) -> u32; }
    let __r = PPCAcceptSync(pb);
    __r as OSErr
}
/// `PPCAcceptSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCAcceptSync(pb: PPCAcceptPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCAcceptAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCAcceptAsync(pb: PPCAcceptPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCAcceptAsync")] fn PPCAcceptAsync(pb: PPCAcceptPBPtr) -> u32; }
    let __r = PPCAcceptAsync(pb);
    __r as OSErr
}
/// `PPCAcceptAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCAcceptAsync(pb: PPCAcceptPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCRejectSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCRejectSync(pb: PPCRejectPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCRejectSync")] fn PPCRejectSync(pb: PPCRejectPBPtr) -> u32; }
    let __r = PPCRejectSync(pb);
    __r as OSErr
}
/// `PPCRejectSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCRejectSync(pb: PPCRejectPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCRejectAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCRejectAsync(pb: PPCRejectPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCRejectAsync")] fn PPCRejectAsync(pb: PPCRejectPBPtr) -> u32; }
    let __r = PPCRejectAsync(pb);
    __r as OSErr
}
/// `PPCRejectAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCRejectAsync(pb: PPCRejectPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7005, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCWriteSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCWriteSync(pb: PPCWritePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCWriteSync")] fn PPCWriteSync(pb: PPCWritePBPtr) -> u32; }
    let __r = PPCWriteSync(pb);
    __r as OSErr
}
/// `PPCWriteSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCWriteSync(pb: PPCWritePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCWriteAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCWriteAsync(pb: PPCWritePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCWriteAsync")] fn PPCWriteAsync(pb: PPCWritePBPtr) -> u32; }
    let __r = PPCWriteAsync(pb);
    __r as OSErr
}
/// `PPCWriteAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCWriteAsync(pb: PPCWritePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCReadSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCReadSync(pb: PPCReadPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCReadSync")] fn PPCReadSync(pb: PPCReadPBPtr) -> u32; }
    let __r = PPCReadSync(pb);
    __r as OSErr
}
/// `PPCReadSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCReadSync(pb: PPCReadPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCReadAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCReadAsync(pb: PPCReadPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCReadAsync")] fn PPCReadAsync(pb: PPCReadPBPtr) -> u32; }
    let __r = PPCReadAsync(pb);
    __r as OSErr
}
/// `PPCReadAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCReadAsync(pb: PPCReadPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7007, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCEndSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCEndSync(pb: PPCEndPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCEndSync")] fn PPCEndSync(pb: PPCEndPBPtr) -> u32; }
    let __r = PPCEndSync(pb);
    __r as OSErr
}
/// `PPCEndSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCEndSync(pb: PPCEndPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCEndAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCEndAsync(pb: PPCEndPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCEndAsync")] fn PPCEndAsync(pb: PPCEndPBPtr) -> u32; }
    let __r = PPCEndAsync(pb);
    __r as OSErr
}
/// `PPCEndAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCEndAsync(pb: PPCEndPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCCloseSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCCloseSync(pb: PPCClosePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCCloseSync")] fn PPCCloseSync(pb: PPCClosePBPtr) -> u32; }
    let __r = PPCCloseSync(pb);
    __r as OSErr
}
/// `PPCCloseSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCCloseSync(pb: PPCClosePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCCloseAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCCloseAsync(pb: PPCClosePBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCCloseAsync")] fn PPCCloseAsync(pb: PPCClosePBPtr) -> u32; }
    let __r = PPCCloseAsync(pb);
    __r as OSErr
}
/// `PPCCloseAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCCloseAsync(pb: PPCClosePBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7009, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `IPCListPortsSync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IPCListPortsSync(pb: IPCListPortsPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IPCListPortsSync")] fn IPCListPortsSync(pb: IPCListPortsPBPtr) -> u32; }
    let __r = IPCListPortsSync(pb);
    __r as OSErr
}
/// `IPCListPortsSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IPCListPortsSync(pb: IPCListPortsPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `IPCListPortsAsync`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IPCListPortsAsync(pb: IPCListPortsPBPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IPCListPortsAsync")] fn IPCListPortsAsync(pb: IPCListPortsPBPtr) -> u32; }
    let __r = IPCListPortsAsync(pb);
    __r as OSErr
}
/// `IPCListPortsAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IPCListPortsAsync(pb: IPCListPortsPBPtr) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DeleteUserIdentity`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DeleteUserIdentity(userRef: u32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DeleteUserIdentity")] fn DeleteUserIdentity(userRef: u32) -> u32; }
    let __r = DeleteUserIdentity(userRef);
    __r as OSErr
}
/// `DeleteUserIdentity`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DeleteUserIdentity(userRef: u32) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700C, 0xA0DD",
        inout("a0") userRef as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetDefaultUser`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDefaultUser(userRef: *mut u32, userName: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDefaultUser")] fn GetDefaultUser(userRef: *mut u32, userName: *mut Byte) -> u32; }
    let __r = GetDefaultUser(userRef, userName);
    __r as OSErr
}

/// `StartSecureSession`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn StartSecureSession(pb: PPCStartPBPtr, userName: *mut Byte, useDefault: Boolean, allowGuest: Boolean, guestSelected: *mut Boolean, prompt: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_StartSecureSession")] fn StartSecureSession(pb: PPCStartPBPtr, userName: *mut Byte, useDefault: Boolean, allowGuest: Boolean, guestSelected: *mut Boolean, prompt: ConstStr255Param) -> u32; }
    let __r = StartSecureSession(pb, userName, useDefault, allowGuest, guestSelected, prompt);
    __r as OSErr
}

/// `PPCBrowser`, from the SDK's `PPC`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PPCBrowser(prompt: ConstStr255Param, applListLabel: ConstStr255Param, defaultSpecified: Boolean, theLocation: *mut LocationNameRec, thePortInfo: *mut PortInfoRec, portFilter: PPCFilterUPP, theLocNBPType: ConstStr32Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PPCBrowser")] fn PPCBrowser(prompt: ConstStr255Param, applListLabel: ConstStr255Param, defaultSpecified: Boolean, theLocation: *mut LocationNameRec, thePortInfo: *mut PortInfoRec, portFilter: PPCFilterUPP, theLocNBPType: ConstStr32Param) -> u32; }
    let __r = PPCBrowser(prompt, applListLabel, defaultSpecified, theLocation, thePortInfo, portFilter, theLocNBPType);
    __r as OSErr
}
/// `PPCBrowser`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCBrowser(prompt: ConstStr255Param, applListLabel: ConstStr255Param, defaultSpecified: Boolean, theLocation: *mut LocationNameRec, thePortInfo: *mut PortInfoRec, portFilter: PPCFilterUPP, theLocNBPType: ConstStr32Param) -> OSErr {
    let __a: [u32; 7] = [prompt as usize as u32, applListLabel as usize as u32, defaultSpecified as u32, theLocation as usize as u32, thePortInfo as usize as u32, portFilter as usize as u32, theLocNBPType as usize as u32];
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l (0,%a0), -(%sp)",
        "move.l (4,%a0), -(%sp)",
        "move.b (11,%a0), -(%sp)",
        "move.l (12,%a0), -(%sp)",
        "move.l (16,%a0), -(%sp)",
        "move.l (20,%a0), -(%sp)",
        "move.l (24,%a0), -(%sp)",
        ".short 0x303C, 0x0D00, 0xA82B",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        inout("a0") __a.as_ptr() => _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `PPCKillSync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCKillSync(pb: *mut c_void) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA0DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PPCKillAsync`, from the SDK's `PPC`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PPCKillAsync(pb: *mut c_void) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA4DD",
        inout("a0") pb as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitPack` (trap `0xA9E5`), from the SDK's `Package`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitPack")] pub fn InitPack(packid: INTEGER);
}
/// `InitPack` (trap `0xA9E5`), from the SDK's `Package`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitPack(packid: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0xA9E5",
        a0 = in(reg) packid as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `InitAllPacks` (trap `0xA9E6`), from the SDK's `Package`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_InitAllPacks")] pub fn InitAllPacks();
}
/// `InitAllPacks` (trap `0xA9E6`), from the SDK's `Package`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn InitAllPacks() {
    ::core::arch::asm!(
        ".short 0xA9E6",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AOn`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AOn")] pub fn AOn();
}
/// `AOn`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AOn() {
    ::core::arch::asm!(
        ".short 0x7004, 0xA685",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AOnIgnoreModem`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AOnIgnoreModem")] pub fn AOnIgnoreModem();
}
/// `AOnIgnoreModem`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AOnIgnoreModem() {
    ::core::arch::asm!(
        ".short 0x7005, 0xA685",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BOn`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BOn")] pub fn BOn();
}
/// `BOn`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BOn() {
    ::core::arch::asm!(
        ".short 0x7000, 0xA685",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AOff`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AOff")] pub fn AOff();
}
/// `AOff`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AOff() {
    ::core::arch::asm!(
        ".short 0x7084, 0xA685",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `BOff`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BOff")] pub fn BOff();
}
/// `BOff`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BOff() {
    ::core::arch::asm!(
        ".short 0x7080, 0xA685",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCPUSpeed`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCPUSpeed")] pub fn GetCPUSpeed() -> i32;
}
/// `GetCPUSpeed`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCPUSpeed() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x70FF, 0xA485",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `IdleUpdate` (trap `0xA285`), from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IdleUpdate")] pub fn IdleUpdate() -> i32;
}
/// `IdleUpdate` (trap `0xA285`), from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IdleUpdate() -> i32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA285",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as i32
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableIdle`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableIdle")] pub fn EnableIdle();
}
/// `EnableIdle`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EnableIdle() {
    ::core::arch::asm!(
        ".short 0x7000, 0xA485",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DisableIdle`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisableIdle")] pub fn DisableIdle();
}
/// `DisableIdle`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DisableIdle() {
    ::core::arch::asm!(
        ".short 0x7001, 0xA485",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SleepQInstall` (trap `0xA28A`), from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SleepQInstall")] pub fn SleepQInstall(qRecPtr: SleepQRecPtr);
}
/// `SleepQInstall` (trap `0xA28A`), from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SleepQInstall(qRecPtr: SleepQRecPtr) {
    ::core::arch::asm!(
        ".short 0xA28A",
        inout("a0") qRecPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SleepQRemove` (trap `0xA48A`), from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SleepQRemove")] pub fn SleepQRemove(qRecPtr: SleepQRecPtr);
}
/// `SleepQRemove` (trap `0xA48A`), from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SleepQRemove(qRecPtr: SleepQRecPtr) {
    ::core::arch::asm!(
        ".short 0xA48A",
        inout("a0") qRecPtr as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetTimeout`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetTimeout")] pub fn SetTimeout(count: INTEGER);
}
/// `SetTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetTimeout(count: INTEGER) {
    ::core::arch::asm!(
        ".short 0x207C, 0x0000, 0x0001, 0xA07F",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") count as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetTimeout`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetTimeout")] pub fn GetTimeout(count: *mut INTEGER);
}
/// `GetTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetTimeout(count: *mut INTEGER) {
    let __o_count: u32;
    ::core::arch::asm!(
        ".short 0x207C, 0x0000, 0x0000, 0xA07F",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __o_count,
        lateout("d1") _,
        lateout("d2") _,
    );
    if !count.is_null() { *(count as *mut u16) = __o_count as u16; }
}

/// `BatteryStatus`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BatteryStatus(status: *mut Byte, power: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BatteryStatus")] fn BatteryStatus(status: *mut Byte, power: *mut Byte) -> u32; }
    let __r = BatteryStatus(status, power);
    __r as OSErr
}
/// `BatteryStatus`, from the SDK's `Power`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn BatteryStatus(status: *mut Byte, power: *mut Byte) -> OSErr {
    extern "C" { fn __mtb_BatteryStatus(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_BatteryStatus(status as usize as u32, power as usize as u32);
    (__r as u16) as OSErr
}

/// `ModemStatus`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn ModemStatus(status: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_ModemStatus")] fn ModemStatus(status: *mut Byte) -> u32; }
    let __r = ModemStatus(status);
    __r as OSErr
}
/// `ModemStatus`, from the SDK's `Power`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn ModemStatus(status: *mut Byte) -> OSErr {
    extern "C" { fn __mtb_ModemStatus(_a0: u32) -> u32; }
    let __r = __mtb_ModemStatus(status as usize as u32);
    (__r as u16) as OSErr
}

/// `GetWUTime`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetWUTime(wTime: *mut i32, wFlag: *mut Byte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWUTime")] fn GetWUTime(wTime: *mut i32, wFlag: *mut Byte) -> u32; }
    let __r = GetWUTime(wTime, wFlag);
    __r as OSErr
}
/// `GetWUTime`, from the SDK's `Power`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn GetWUTime(wTime: *mut i32, wFlag: *mut Byte) -> OSErr {
    extern "C" { fn __mtb_GetWUTime(_a0: u32, _a1: u32) -> u32; }
    let __r = __mtb_GetWUTime(wTime as usize as u32, wFlag as usize as u32);
    (__r as u16) as OSErr
}

/// `SetWUTime`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetWUTime(wTime: i32) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWUTime")] fn SetWUTime(wTime: i32) -> u32; }
    let __r = SetWUTime(wTime);
    __r as OSErr
}
/// `SetWUTime`, from the SDK's `Power`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn SetWUTime(wTime: i32) -> OSErr {
    extern "C" { fn __mtb_SetWUTime(_a0: u32) -> u32; }
    let __r = __mtb_SetWUTime(wTime as u32);
    (__r as u16) as OSErr
}

/// `DisableWUTime`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DisableWUTime() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DisableWUTime")] fn DisableWUTime() -> u32; }
    let __r = DisableWUTime();
    __r as OSErr
}
/// `DisableWUTime`, from the SDK's `Power`.
///
/// On 68k this is the SDK's C code for the call (`src/glue68k.c`).
#[cfg(target_arch = "m68k")]
#[inline]
pub unsafe fn DisableWUTime() -> OSErr {
    extern "C" { fn __mtb_DisableWUTime() -> u32; }
    let __r = __mtb_DisableWUTime();
    (__r as u16) as OSErr
}

/// `PMSelectorCount`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PMSelectorCount() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PMSelectorCount")] fn PMSelectorCount() -> u32; }
    let __r = PMSelectorCount();
    __r as INTEGER
}
/// `PMSelectorCount`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PMSelectorCount() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7000, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PMFeatures`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PMFeatures")] pub fn PMFeatures() -> UInt32;
}
/// `PMFeatures`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PMFeatures() -> UInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7001, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as UInt32
}

/// `GetSleepTimeout`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSleepTimeout() -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSleepTimeout")] fn GetSleepTimeout() -> u32; }
    let __r = GetSleepTimeout();
    __r as UInt8
}
/// `GetSleepTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSleepTimeout() -> UInt8 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7002, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as UInt8
}

/// `GetHardDiskTimeout`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetHardDiskTimeout() -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetHardDiskTimeout")] fn GetHardDiskTimeout() -> u32; }
    let __r = GetHardDiskTimeout();
    __r as UInt8
}
/// `GetHardDiskTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetHardDiskTimeout() -> UInt8 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7004, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as UInt8
}

/// `HardDiskPowered`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HardDiskPowered() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HardDiskPowered")] fn HardDiskPowered() -> u32; }
    let __r = HardDiskPowered();
    __r as Boolean
}
/// `HardDiskPowered`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HardDiskPowered() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7006, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SpinDownHardDisk`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SpinDownHardDisk")] pub fn SpinDownHardDisk();
}
/// `SpinDownHardDisk`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SpinDownHardDisk() {
    ::core::arch::asm!(
        ".short 0x7007, 0xA09E",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `IsSpindownDisabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsSpindownDisabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsSpindownDisabled")] fn IsSpindownDisabled() -> u32; }
    let __r = IsSpindownDisabled();
    __r as Boolean
}
/// `IsSpindownDisabled`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsSpindownDisabled() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7008, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `HardDiskQInstall`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HardDiskQInstall(theElement: *mut HDQueueElement) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HardDiskQInstall")] fn HardDiskQInstall(theElement: *mut HDQueueElement) -> u32; }
    let __r = HardDiskQInstall(theElement);
    __r as OSErr
}
/// `HardDiskQInstall`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HardDiskQInstall(theElement: *mut HDQueueElement) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700A, 0xA09E",
        inout("a0") theElement as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `HardDiskQRemove`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn HardDiskQRemove(theElement: *mut HDQueueElement) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_HardDiskQRemove")] fn HardDiskQRemove(theElement: *mut HDQueueElement) -> u32; }
    let __r = HardDiskQRemove(theElement);
    __r as OSErr
}
/// `HardDiskQRemove`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn HardDiskQRemove(theElement: *mut HDQueueElement) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700B, 0xA09E",
        inout("a0") theElement as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetIntModemInfo`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetIntModemInfo")] pub fn GetIntModemInfo() -> UInt32;
}
/// `GetIntModemInfo`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetIntModemInfo() -> UInt32 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x700E, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as UInt32
}

/// `MaximumProcessorSpeed`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MaximumProcessorSpeed() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MaximumProcessorSpeed")] fn MaximumProcessorSpeed() -> u32; }
    let __r = MaximumProcessorSpeed();
    __r as INTEGER
}
/// `MaximumProcessorSpeed`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn MaximumProcessorSpeed() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7010, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `CurrentProcessorSpeed`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn CurrentProcessorSpeed() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_CurrentProcessorSpeed")] fn CurrentProcessorSpeed() -> u32; }
    let __r = CurrentProcessorSpeed();
    __r as INTEGER
}
/// `CurrentProcessorSpeed`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn CurrentProcessorSpeed() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7011, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `FullProcessorSpeed`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn FullProcessorSpeed() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_FullProcessorSpeed")] fn FullProcessorSpeed() -> u32; }
    let __r = FullProcessorSpeed();
    __r as Boolean
}
/// `FullProcessorSpeed`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn FullProcessorSpeed() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7012, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `GetSCSIDiskModeAddress`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSCSIDiskModeAddress() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSCSIDiskModeAddress")] fn GetSCSIDiskModeAddress() -> u32; }
    let __r = GetSCSIDiskModeAddress();
    __r as INTEGER
}
/// `GetSCSIDiskModeAddress`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSCSIDiskModeAddress() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7014, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWakeupTimer`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWakeupTimer")] pub fn GetWakeupTimer(theTime: *mut WakeupTime);
}
/// `GetWakeupTimer`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetWakeupTimer(theTime: *mut WakeupTime) {
    ::core::arch::asm!(
        ".short 0x7016, 0xA09E",
        inout("a0") theTime as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWakeupTimer`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWakeupTimer")] pub fn SetWakeupTimer(theTime: *mut WakeupTime);
}
/// `SetWakeupTimer`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetWakeupTimer(theTime: *mut WakeupTime) {
    ::core::arch::asm!(
        ".short 0x7017, 0xA09E",
        inout("a0") theTime as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `IsProcessorCyclingEnabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsProcessorCyclingEnabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsProcessorCyclingEnabled")] fn IsProcessorCyclingEnabled() -> u32; }
    let __r = IsProcessorCyclingEnabled();
    __r as Boolean
}
/// `IsProcessorCyclingEnabled`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsProcessorCyclingEnabled() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7018, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `BatteryCount`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn BatteryCount() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_BatteryCount")] fn BatteryCount() -> u32; }
    let __r = BatteryCount();
    __r as INTEGER
}
/// `BatteryCount`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn BatteryCount() -> INTEGER {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701A, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as INTEGER
}

/// `GetDimmingTimeout`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDimmingTimeout() -> UInt8 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDimmingTimeout")] fn GetDimmingTimeout() -> u32; }
    let __r = GetDimmingTimeout();
    __r as UInt8
}
/// `GetDimmingTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDimmingTimeout() -> UInt8 {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x701D, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as UInt8
}

/// `IsDimmingControlDisabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsDimmingControlDisabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsDimmingControlDisabled")] fn IsDimmingControlDisabled() -> u32; }
    let __r = IsDimmingControlDisabled();
    __r as Boolean
}
/// `IsDimmingControlDisabled`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsDimmingControlDisabled() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7020, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `IsAutoSlpControlDisabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsAutoSlpControlDisabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsAutoSlpControlDisabled")] fn IsAutoSlpControlDisabled() -> u32; }
    let __r = IsAutoSlpControlDisabled();
    __r as Boolean
}
/// `IsAutoSlpControlDisabled`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn IsAutoSlpControlDisabled() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7021, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

/// `PMgrStateQInstall`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PMgrStateQInstall(theElement: *mut PMgrQueueElement) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PMgrStateQInstall")] fn PMgrStateQInstall(theElement: *mut PMgrQueueElement) -> u32; }
    let __r = PMgrStateQInstall(theElement);
    __r as OSErr
}
/// `PMgrStateQInstall`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PMgrStateQInstall(theElement: *mut PMgrQueueElement) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7022, 0xA09E",
        inout("a0") theElement as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `PMgrStateQRemove`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PMgrStateQRemove(theElement: *mut PMgrQueueElement) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PMgrStateQRemove")] fn PMgrStateQRemove(theElement: *mut PMgrQueueElement) -> u32; }
    let __r = PMgrStateQRemove(theElement);
    __r as OSErr
}
/// `PMgrStateQRemove`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PMgrStateQRemove(theElement: *mut PMgrQueueElement) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7023, 0xA09E",
        inout("a0") theElement as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `DelaySystemIdle`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn DelaySystemIdle() -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DelaySystemIdle")] fn DelaySystemIdle() -> u32; }
    let __r = DelaySystemIdle();
    __r as OSErr
}
/// `DelaySystemIdle`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DelaySystemIdle() -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7025, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetStartupTimer`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetStartupTimer(theTime: *mut StartupTime) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetStartupTimer")] fn GetStartupTimer(theTime: *mut StartupTime) -> u32; }
    let __r = GetStartupTimer(theTime);
    __r as OSErr
}
/// `GetStartupTimer`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetStartupTimer(theTime: *mut StartupTime) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7026, 0xA09E",
        inout("a0") theTime as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SetStartupTimer`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetStartupTimer(theTime: *mut StartupTime) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetStartupTimer")] fn SetStartupTimer(theTime: *mut StartupTime) -> u32; }
    let __r = SetStartupTimer(theTime);
    __r as OSErr
}
/// `SetStartupTimer`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetStartupTimer(theTime: *mut StartupTime) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7027, 0xA09E",
        inout("a0") theTime as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetLastActivity`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetLastActivity(theActivity: *mut ActivityInfo) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetLastActivity")] fn GetLastActivity(theActivity: *mut ActivityInfo) -> u32; }
    let __r = GetLastActivity(theActivity);
    __r as OSErr
}
/// `GetLastActivity`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetLastActivity(theActivity: *mut ActivityInfo) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7028, 0xA09E",
        inout("a0") theActivity as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetSoundMixerState`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetSoundMixerState")] fn GetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> u32; }
    let __r = GetSoundMixerState(theSoundMixerByte);
    __r as OSErr
}
/// `GetSoundMixerState`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x7029, 0xA09E",
        inout("a0") theSoundMixerByte as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `SetSoundMixerState`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSoundMixerState")] fn SetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> u32; }
    let __r = SetSoundMixerState(theSoundMixerByte);
    __r as OSErr
}
/// `SetSoundMixerState`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSoundMixerState(theSoundMixerByte: *mut SoundMixerByte) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702A, 0xA09E",
        inout("a0") theSoundMixerByte as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `GetDimSuspendState`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetDimSuspendState() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDimSuspendState")] fn GetDimSuspendState() -> u32; }
    let __r = GetDimSuspendState();
    __r as Boolean
}
/// `GetDimSuspendState`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetDimSuspendState() -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x702B, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetSleepTimeout`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSleepTimeout")] pub fn SetSleepTimeout(timeout: UInt8);
}
/// `SetSleepTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSleepTimeout(timeout: UInt8) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0003, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") timeout as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetHardDiskTimeout`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetHardDiskTimeout")] pub fn SetHardDiskTimeout(timeout: UInt8);
}
/// `SetHardDiskTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetHardDiskTimeout(timeout: UInt8) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0005, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") timeout as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetSpindownDisable`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSpindownDisable")] pub fn SetSpindownDisable(setDisable: Boolean);
}
/// `SetSpindownDisable`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSpindownDisable(setDisable: Boolean) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0009, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") setDisable as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AutoSleepControl`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AutoSleepControl")] pub fn AutoSleepControl(enableSleep: Boolean);
}
/// `AutoSleepControl`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn AutoSleepControl(enableSleep: Boolean) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x000D, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") enableSleep as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetIntModemState`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetIntModemState")] pub fn SetIntModemState(theState: INTEGER);
}
/// `SetIntModemState`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetIntModemState(theState: INTEGER) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x000F, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") theState as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `SetProcessorSpeed`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetProcessorSpeed(fullSpeed: Boolean) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetProcessorSpeed")] fn SetProcessorSpeed(fullSpeed: Boolean) -> u32; }
    let __r = SetProcessorSpeed(fullSpeed);
    __r as Boolean
}
/// `SetProcessorSpeed`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetProcessorSpeed(fullSpeed: Boolean) -> Boolean {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0013, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") fullSpeed as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetSCSIDiskModeAddress`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetSCSIDiskModeAddress")] pub fn SetSCSIDiskModeAddress(scsiAddress: INTEGER);
}
/// `SetSCSIDiskModeAddress`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetSCSIDiskModeAddress(scsiAddress: INTEGER) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0015, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") scsiAddress as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableProcessorCycling`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableProcessorCycling")] pub fn EnableProcessorCycling(enable: Boolean);
}
/// `EnableProcessorCycling`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn EnableProcessorCycling(enable: Boolean) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0019, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") enable as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDimmingTimeout`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDimmingTimeout")] pub fn SetDimmingTimeout(timeout: UInt8);
}
/// `SetDimmingTimeout`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDimmingTimeout(timeout: UInt8) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x001E, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") timeout as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `DimmingControl`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_DimmingControl")] pub fn DimmingControl(enableSleep: Boolean);
}
/// `DimmingControl`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn DimmingControl(enableSleep: Boolean) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x001F, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") enableSleep as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `UpdateSystemActivity`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn UpdateSystemActivity(activity: UInt8) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdateSystemActivity")] fn UpdateSystemActivity(activity: UInt8) -> u32; }
    let __r = UpdateSystemActivity(activity);
    __r as OSErr
}
/// `UpdateSystemActivity`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn UpdateSystemActivity(activity: UInt8) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x0024, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") activity as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDimSuspendState`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDimSuspendState")] pub fn SetDimSuspendState(dimSuspendState: Boolean);
}
/// `SetDimSuspendState`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetDimSuspendState(dimSuspendState: Boolean) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x002C, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") dimSuspendState as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetScaledBatteryInfo`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetScaledBatteryInfo")] pub fn GetScaledBatteryInfo(whichBattery: INTEGER, theInfo: *mut BatteryInfo);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetBatteryVoltage`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBatteryVoltage")] pub fn GetBatteryVoltage(whichBattery: INTEGER) -> Fixed;
}
/// `GetBatteryVoltage`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetBatteryVoltage(whichBattery: INTEGER) -> Fixed {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x001B, 0xA09E",
        lateout("a0") _,
        lateout("a1") _,
        inout("d0") whichBattery as i32 as u32 => __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    __r as Fixed
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetBatteryTimes`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetBatteryTimes")] pub fn GetBatteryTimes(whichBattery: INTEGER, theTimes: *mut BatteryTimeRec);
}
/// `GetBatteryTimes`, from the SDK's `Power`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetBatteryTimes(whichBattery: INTEGER, theTimes: *mut BatteryTimeRec) {
    ::core::arch::asm!(
        ".short 0x4840, 0x303C, 0x001C, 0xA09E",
        inout("a0") theTimes as usize as u32 => _,
        lateout("a1") _,
        inout("d0") whichBattery as i32 as u32 => _,
        lateout("d1") _,
        lateout("d2") _,
    );
}

/// `MinimumProcessorSpeed`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn MinimumProcessorSpeed() -> i16 {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_MinimumProcessorSpeed")] fn MinimumProcessorSpeed() -> u32; }
    let __r = MinimumProcessorSpeed();
    __r as i16
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddDevicePowerHandler`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddDevicePowerHandler")] pub fn AddDevicePowerHandler(regEntryID: RegEntryIDPtr, handler: PowerHandlerProcPtr, refCon: UInt32, deviceType: *mut c_char) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `AddPowerSource`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_AddPowerSource")] pub fn AddPowerSource(ioPowerSource: *mut PowerSourceParamBlock) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnablePCIPowerOff`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnablePCIPowerOff")] pub fn EnablePCIPowerOff(inEnable: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `EnableServerMode`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_EnableServerMode")] pub fn EnableServerMode(inEnable: Boolean);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetCoreProcessorTemperature`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCoreProcessorTemperature")] pub fn GetCoreProcessorTemperature(inCpuID: MPCpuID) -> SInt32;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetDevicePowerLevel`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetDevicePowerLevel")] pub fn GetDevicePowerLevel(regEntryID: RegEntryIDPtr, devicePowerLevel: *mut PowerLevel) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `GetWakeOnNetworkOptions`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetWakeOnNetworkOptions")] pub fn GetWakeOnNetworkOptions() -> OptionBits;
}

/// `IsPCIPowerOffDisabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsPCIPowerOffDisabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsPCIPowerOffDisabled")] fn IsPCIPowerOffDisabled() -> u32; }
    let __r = IsPCIPowerOffDisabled();
    __r as Boolean
}

/// `IsServerModeEnabled`, from the SDK's `Power`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn IsServerModeEnabled() -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_IsServerModeEnabled")] fn IsServerModeEnabled() -> u32; }
    let __r = IsServerModeEnabled();
    __r as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveDevicePowerHandler`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveDevicePowerHandler")] pub fn RemoveDevicePowerHandler(regEntryID: RegEntryIDPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemoveDevicePowerHandlerForProc`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemoveDevicePowerHandlerForProc")] pub fn RemoveDevicePowerHandlerForProc(proc: PowerHandlerProcPtr) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `RemovePowerSource`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_RemovePowerSource")] pub fn RemovePowerSource(inSourceID: PowerSourceID) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetDevicePowerLevel`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetDevicePowerLevel")] pub fn SetDevicePowerLevel(regEntryID: RegEntryIDPtr, devicePowerLevel: PowerLevel) -> OSStatus;
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `SetWakeOnNetworkOptions`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetWakeOnNetworkOptions")] pub fn SetWakeOnNetworkOptions(inOptions: OptionBits);
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `UpdatePowerSource`, from the SDK's `Power`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_UpdatePowerSource")] pub fn UpdatePowerSource(ioSource: *mut PowerSourceParamBlock) -> OSStatus;
}

/// `PrError`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrError() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrError")] fn PrError() -> u32; }
    let __r = PrError();
    __r as INTEGER
}
/// `PrError`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrError() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x2F3C, 0xBA00, 0x0000, 0xA8FD",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrSetError`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrSetError")] pub fn PrSetError(iErr: INTEGER);
}
/// `PrSetError`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrSetError(iErr: INTEGER) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        ".short 0x2F3C, 0xC000, 0x0200, 0xA8FD",
        a0 = in(reg) iErr as u16,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrOpen`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrOpen")] pub fn PrOpen();
}
/// `PrOpen`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrOpen() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0xC800, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrClose`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrClose")] pub fn PrClose();
}
/// `PrClose`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrClose() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0xD000, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrDrvrOpen`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrDrvrOpen")] pub fn PrDrvrOpen();
}
/// `PrDrvrOpen`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrDrvrOpen() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0x8000, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrDrvrClose`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrDrvrClose")] pub fn PrDrvrClose();
}
/// `PrDrvrClose`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrDrvrClose() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0x8800, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrCtlCall`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrCtlCall")] pub fn PrCtlCall(iWhichCtl: INTEGER, lParam1: LONGINT, lParam2: LONGINT, lParam3: LONGINT);
}
/// `PrCtlCall`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrCtlCall(iWhichCtl: INTEGER, lParam1: LONGINT, lParam2: LONGINT, lParam3: LONGINT) {
    ::core::arch::asm!(
        "move.w {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        ".short 0x2F3C, 0xA000, 0x0E00, 0xA8FD",
        a0 = in(reg) iWhichCtl as u16,
        a1 = in(reg) lParam1 as u32,
        a2 = in(reg) lParam2 as u32,
        a3 = in(reg) lParam3 as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrDrvrDCE`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrDrvrDCE")] pub fn PrDrvrDCE() -> Handle;
}
/// `PrDrvrDCE`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrDrvrDCE() -> Handle {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        ".short 0x2F3C, 0x9400, 0x0000, 0xA8FD",
        "move.l (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as Handle
}

/// `PrDrvrVers`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrDrvrVers() -> INTEGER {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrDrvrVers")] fn PrDrvrVers() -> u32; }
    let __r = PrDrvrVers();
    __r as INTEGER
}
/// `PrDrvrVers`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrDrvrVers() -> INTEGER {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        ".short 0x2F3C, 0x9A00, 0x0000, 0xA8FD",
        "move.w (%sp)+, %d0",
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as INTEGER
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrJobInit`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrJobInit")] pub fn PrJobInit(hPrint: THPrint) -> TPPrDlg;
}
/// `PrJobInit`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrJobInit(hPrint: THPrint) -> TPPrDlg {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x4404, 0x0410, 0xA8FD",
        "move.l (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TPPrDlg
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrStlInit`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrStlInit")] pub fn PrStlInit(hPrint: THPrint) -> TPPrDlg;
}
/// `PrStlInit`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrStlInit(hPrint: THPrint) -> TPPrDlg {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x3C04, 0x040C, 0xA8FD",
        "move.l (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TPPrDlg
}

/// `PrDlgMain`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrDlgMain(hPrint: THPrint, initfptr: ProcPtr) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrDlgMain")] fn PrDlgMain(hPrint: THPrint, initfptr: ProcPtr) -> u32; }
    let __r = PrDlgMain(hPrint, initfptr);
    __r as Boolean
}
/// `PrDlgMain`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrDlgMain(hPrint: THPrint, initfptr: ProcPtr) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x4A04, 0x0894, 0xA8FD",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        a1 = in(reg) ::core::mem::transmute::<ProcPtr, u32>(initfptr),
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrGeneral`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrGeneral")] pub fn PrGeneral(pData: Ptr);
}
/// `PrGeneral`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrGeneral(pData: Ptr) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x7007, 0x0480, 0xA8FD",
        a0 = in(reg) pData as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrOpenDoc`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrOpenDoc")] pub fn PrOpenDoc(hPrint: THPrint, port: TPPrPort, pIOBuf: Ptr) -> TPPrPort;
}
/// `PrOpenDoc`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrOpenDoc(hPrint: THPrint, port: TPPrPort, pIOBuf: Ptr) -> TPPrPort {
    let __r: u32;
    ::core::arch::asm!(
        "clr.l -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x2F3C, 0x0400, 0x0C00, 0xA8FD",
        "move.l (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        a1 = in(reg) port as usize as u32,
        a2 = in(reg) pIOBuf as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as usize as TPPrPort
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrOpenPage`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrOpenPage")] pub fn PrOpenPage(port: TPPrPort, pPageFrame: TPRect);
}
/// `PrOpenPage`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrOpenPage(port: TPPrPort, pPageFrame: TPRect) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x1000, 0x0808, 0xA8FD",
        a0 = in(reg) port as usize as u32,
        a1 = in(reg) pPageFrame as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrClosePage`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrClosePage")] pub fn PrClosePage(pPrPort: TPPrPort);
}
/// `PrClosePage`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrClosePage(pPrPort: TPPrPort) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x1800, 0x040C, 0xA8FD",
        a0 = in(reg) pPrPort as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrCloseDoc`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrCloseDoc")] pub fn PrCloseDoc(port: TPPrPort);
}
/// `PrCloseDoc`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrCloseDoc(port: TPPrPort) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x0800, 0x0484, 0xA8FD",
        a0 = in(reg) port as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrPicFile`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrPicFile")] pub fn PrPicFile(hPrint: THPrint, pPrPort: TPPrPort, pIOBuf: Ptr, pDevBuf: Ptr, prStatus: *mut TPrStatus);
}
/// `PrPicFile`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrPicFile(hPrint: THPrint, pPrPort: TPPrPort, pIOBuf: Ptr, pDevBuf: Ptr, prStatus: *mut TPrStatus) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        "move.l {a3}, -(%sp)",
        "move.l {a4}, -(%sp)",
        ".short 0x2F3C, 0x6005, 0x1480, 0xA8FD",
        a0 = in(reg) hPrint as usize as u32,
        a1 = in(reg) pPrPort as usize as u32,
        a2 = in(reg) pIOBuf as usize as u32,
        a3 = in(reg) pDevBuf as usize as u32,
        a4 = in(reg) prStatus as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrintDefault`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrintDefault")] pub fn PrintDefault(hPrint: THPrint);
}
/// `PrintDefault`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrintDefault(hPrint: THPrint) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x2004, 0x0480, 0xA8FD",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `PrValidate`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrValidate(hPrint: THPrint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrValidate")] fn PrValidate(hPrint: THPrint) -> u32; }
    let __r = PrValidate(hPrint);
    __r as Boolean
}
/// `PrValidate`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrValidate(hPrint: THPrint) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x5204, 0x0498, 0xA8FD",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PrStlDialog`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrStlDialog(hPrint: THPrint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrStlDialog")] fn PrStlDialog(hPrint: THPrint) -> u32; }
    let __r = PrStlDialog(hPrint);
    __r as Boolean
}
/// `PrStlDialog`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrStlDialog(hPrint: THPrint) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x2A04, 0x0484, 0xA8FD",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

/// `PrJobDialog`, from the SDK's `PrintMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn PrJobDialog(hPrint: THPrint) -> Boolean {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrJobDialog")] fn PrJobDialog(hPrint: THPrint) -> u32; }
    let __r = PrJobDialog(hPrint);
    __r as Boolean
}
/// `PrJobDialog`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrJobDialog(hPrint: THPrint) -> Boolean {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x2F3C, 0x3204, 0x0488, 0xA8FD",
        "move.w (%sp)+, %d0",
        a0 = in(reg) hPrint as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    ((__r >> 8) as u8) as Boolean
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrJobMerge`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrJobMerge")] pub fn PrJobMerge(hPrintSrc: THPrint, hPrintDst: THPrint);
}
/// `PrJobMerge`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrJobMerge(hPrintSrc: THPrint, hPrintDst: THPrint) {
    ::core::arch::asm!(
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x2F3C, 0x5804, 0x089C, 0xA8FD",
        a0 = in(reg) hPrintSrc as usize as u32,
        a1 = in(reg) hPrintDst as usize as u32,
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrPurge`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrPurge")] pub fn PrPurge();
}
/// `PrPurge`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrPurge() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0xA800, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

#[cfg(not(target_arch = "m68k"))]
extern "C" {
    /// `PrNoPurge`, from the SDK's `PrintMgr`.
    #[cfg_attr(target_arch = "powerpc", link_name = "__imp_PrNoPurge")] pub fn PrNoPurge();
}
/// `PrNoPurge`, from the SDK's `PrintMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn PrNoPurge() {
    ::core::arch::asm!(
        ".short 0x2F3C, 0xB000, 0x0000, 0xA8FD",
        lateout("d0") _,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
}

/// `GetCurrentProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetCurrentProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetCurrentProcess")] fn GetCurrentProcess(serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = GetCurrentProcess(serial_number);
    __r as OSErr
}
/// `GetCurrentProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetCurrentProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0037, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetNextProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetNextProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetNextProcess")] fn GetNextProcess(serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = GetNextProcess(serial_number);
    __r as OSErr
}
/// `GetNextProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetNextProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x0038, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetProcessInformation`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetProcessInformation(serial_number: *mut ProcessSerialNumber, info: ProcessInfoPtr) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetProcessInformation")] fn GetProcessInformation(serial_number: *mut ProcessSerialNumber, info: ProcessInfoPtr) -> u32; }
    let __r = GetProcessInformation(serial_number, info);
    __r as OSErr
}
/// `GetProcessInformation`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetProcessInformation(serial_number: *mut ProcessSerialNumber, info: ProcessInfoPtr) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x003A, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number as usize as u32,
        a1 = in(reg) info as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SameProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SameProcess(serial_number0: *mut ProcessSerialNumber, serial_number1: *mut ProcessSerialNumber, same_out: *mut Boolean) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SameProcess")] fn SameProcess(serial_number0: *mut ProcessSerialNumber, serial_number1: *mut ProcessSerialNumber, same_out: *mut Boolean) -> u32; }
    let __r = SameProcess(serial_number0, serial_number1, same_out);
    __r as OSErr
}
/// `SameProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SameProcess(serial_number0: *mut ProcessSerialNumber, serial_number1: *mut ProcessSerialNumber, same_out: *mut Boolean) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        "move.l {a2}, -(%sp)",
        ".short 0x3F3C, 0x003D, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number0 as usize as u32,
        a1 = in(reg) serial_number1 as usize as u32,
        a2 = in(reg) same_out as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `SetFrontProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn SetFrontProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_SetFrontProcess")] fn SetFrontProcess(serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = SetFrontProcess(serial_number);
    __r as OSErr
}
/// `SetFrontProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn SetFrontProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x003B, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `WakeUpProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn WakeUpProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_WakeUpProcess")] fn WakeUpProcess(serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = WakeUpProcess(serial_number);
    __r as OSErr
}
/// `WakeUpProcess`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn WakeUpProcess(serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        ".short 0x3F3C, 0x003C, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetProcessSerialNumberFromPortName`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetProcessSerialNumberFromPortName(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetProcessSerialNumberFromPortName")] fn GetProcessSerialNumberFromPortName(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = GetProcessSerialNumberFromPortName(port_name, serial_number);
    __r as OSErr
}
/// `GetProcessSerialNumberFromPortName`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetProcessSerialNumberFromPortName(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0035, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) port_name as usize as u32,
        a1 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetPortNameFromProcessSerialNumber`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetPortNameFromProcessSerialNumber(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetPortNameFromProcessSerialNumber")] fn GetPortNameFromProcessSerialNumber(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> u32; }
    let __r = GetPortNameFromProcessSerialNumber(port_name, serial_number);
    __r as OSErr
}
/// `GetPortNameFromProcessSerialNumber`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn GetPortNameFromProcessSerialNumber(port_name: PPCPortPtr, serial_number: *mut ProcessSerialNumber) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0046, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) port_name as usize as u32,
        a1 = in(reg) serial_number as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `LaunchApplication` (trap `0xA9F2`), from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LaunchApplication(params: *mut LaunchParamBlockRec) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LaunchApplication")] fn LaunchApplication(params: *mut LaunchParamBlockRec) -> u32; }
    let __r = LaunchApplication(params);
    __r as OSErr
}
/// `LaunchApplication` (trap `0xA9F2`), from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LaunchApplication(params: *mut LaunchParamBlockRec) -> OSErr {
    let __r: u32;
    ::core::arch::asm!(
        ".short 0xA9F2",
        inout("a0") params as usize as u32 => _,
        lateout("a1") _,
        lateout("d0") __r,
        lateout("d1") _,
        lateout("d2") _,
    );
    (__r as u16) as OSErr
}

/// `LaunchDeskAccessory`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn LaunchDeskAccessory(pFileSpec: *const FSSpec, pDAName: ConstStr255Param) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_LaunchDeskAccessory")] fn LaunchDeskAccessory(pFileSpec: *const FSSpec, pDAName: ConstStr255Param) -> u32; }
    let __r = LaunchDeskAccessory(pFileSpec, pDAName);
    __r as OSErr
}
/// `LaunchDeskAccessory`, from the SDK's `ProcessMgr`.
#[cfg(target_arch = "m68k")]
#[inline(always)]
pub unsafe fn LaunchDeskAccessory(pFileSpec: *const FSSpec, pDAName: ConstStr255Param) -> OSErr {
    let __r: u16;
    ::core::arch::asm!(
        "clr.w -(%sp)",
        "move.l {a0}, -(%sp)",
        "move.l {a1}, -(%sp)",
        ".short 0x3F3C, 0x0036, 0xA88F",
        "move.w (%sp)+, %d0",
        a0 = in(reg) pFileSpec as usize as u32,
        a1 = in(reg) pDAName as usize as u32,
        lateout("d0") __r,
        lateout("a0") _,
        lateout("d1") _, lateout("d2") _, lateout("a1") _,
    );
    __r as OSErr
}

/// `GetFrontProcess`, from the SDK's `ProcessMgr`.
#[cfg(not(target_arch = "m68k"))]
#[inline(always)]
pub unsafe fn GetFrontProcess(PSN: *mut ProcessSerialNumber) -> OSErr {
    extern "C" { #[cfg_attr(target_arch = "powerpc", link_name = "__imp_GetFrontProcess")] fn GetFrontProcess(PSN: *mut ProcessSerialNumber) -> u32; }
    let __r = GetFrontProcess(PSN);
    __r as OSErr
}
