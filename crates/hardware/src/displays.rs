//! The connected monitors, as Windows knows them.

use crate::text::from_wide;
use std::collections::HashMap;
use std::{mem, ptr};
use toneflip_core::hardware::{Connected, Displays};
use toneflip_core::names::ScreenId;
use windows_sys::Win32::Devices::Display::*;
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::EDD_GET_DEVICE_INTERFACE_NAME;
use windows_sys::core::BOOL;

/// Where a monitor is in Windows' lists.
#[derive(Clone, Debug)]
pub struct Place {
    pub screen: ScreenId,
    pub handle: HMONITOR,
    /// Windows' name for the display, such as `\\.\DISPLAY1`.
    pub display: String,
    /// Which of the monitors on this display it is. There are several if Windows duplicates the picture.
    pub index: usize,
}

/// Every connected monitor.
pub fn places() -> Vec<Place> {
    let mut handles: Vec<HMONITOR> = Vec::new();
    // SAFETY: Windows calls `collect` only during this call, with the address of `handles`.
    unsafe { EnumDisplayMonitors(ptr::null_mut(), ptr::null(), Some(collect), &raw mut handles as LPARAM) };
    handles.into_iter().flat_map(at).collect()
}

pub fn place(screen: &ScreenId) -> Option<Place> {
    places().into_iter().find(|place| place.screen == *screen)
}

unsafe extern "system" fn collect(handle: HMONITOR, _: HDC, _: *mut RECT, handles: LPARAM) -> BOOL {
    // SAFETY: `places` passes the address of its own list, which nobody else uses during the call.
    unsafe { (*(handles as *mut Vec<HMONITOR>)).push(handle) };
    1
}

/// The monitors behind one of Windows' monitor handles.
pub fn at(handle: HMONITOR) -> Vec<Place> {
    // SAFETY: both structures are plain numbers and texts, which may be zero. Each one tells Windows its own size.
    let (mut info, empty): (MONITORINFOEXW, DISPLAY_DEVICEW) = unsafe { (mem::zeroed(), mem::zeroed()) };
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: MONITORINFOEXW starts with a MONITORINFO, and its size says that it is the longer one.
    if unsafe { GetMonitorInfoW(handle, (&raw mut info).cast()) } == 0 {
        return Vec::new();
    }
    let device = |index| {
        let mut device = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..empty };
        // SAFETY: `szDevice` ends with a zero, and `device` has the size that it says.
        let found =
            unsafe { EnumDisplayDevicesW(info.szDevice.as_ptr(), index, &mut device, EDD_GET_DEVICE_INTERFACE_NAME) };
        (found != 0).then_some(device)
    };
    let active = (0..).map_while(device).filter(|device| device.StateFlags & DISPLAY_DEVICE_ACTIVE != 0);
    let place = |(index, device): (usize, DISPLAY_DEVICEW)| {
        let screen = ScreenId::new(&from_wide(&device.DeviceID));
        Place { screen, handle, display: from_wide(&info.szDevice), index }
    };
    active.enumerate().map(place).collect()
}

pub struct Screens;

impl Displays for Screens {
    fn connected(&mut self) -> Vec<Connected> {
        let details = details();
        let connected = |place: Place| {
            let model = place.screen.model()?;
            let digits = place.display.trim_start_matches(|c: char| !c.is_ascii_digit());
            let (name, hdr) = details.get(&key(&place.screen)).cloned().unwrap_or_default();
            Some(Connected { model, number: digits.parse().unwrap_or(0), name, hdr, screen: place.screen })
        };
        places().into_iter().filter_map(connected).collect()
    }
}

/// Windows spells the same path in different cases.
fn key(screen: &ScreenId) -> String {
    screen.as_str().to_ascii_lowercase()
}

/// Each monitor's own name, and whether HDR is on.
fn details() -> HashMap<String, (String, bool)> {
    active_paths().iter().filter_map(|path| detail(&path.targetInfo)).collect()
}

fn active_paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    let (mut paths, mut modes) = (0, 0);
    // SAFETY: Windows only writes the two numbers.
    if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) } != ERROR_SUCCESS {
        return Vec::new();
    }
    // SAFETY: both structures are plain numbers, which may be zero.
    let (path, mode): (DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_MODE_INFO) = unsafe { (mem::zeroed(), mem::zeroed()) };
    let (mut path_list, mut mode_list) = (vec![path; paths as usize], vec![mode; modes as usize]);
    // SAFETY: each list has the length that is passed with it.
    let result = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut paths,
            path_list.as_mut_ptr(),
            &mut modes,
            mode_list.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    path_list.truncate(if result == ERROR_SUCCESS { paths as usize } else { 0 });
    path_list
}

fn detail(target: &DISPLAYCONFIG_PATH_TARGET_INFO) -> Option<(String, (String, bool))> {
    // SAFETY: the structure is plain numbers and texts, which may be zero.
    let mut name: DISPLAYCONFIG_TARGET_DEVICE_NAME = unsafe { mem::zeroed() };
    name.header = header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, target);
    // SAFETY: the header holds the structure's type and size.
    if unsafe { DisplayConfigGetDeviceInfo(&mut name.header) } != 0 {
        return None;
    }
    let screen = ScreenId::new(&from_wide(&name.monitorDevicePath));
    Some((key(&screen), (from_wide(&name.monitorFriendlyDeviceName), hdr(target))))
}

/// Windows 11 24H2 tells HDR apart from its automatic colour management. The bindings don't have this one yet.
#[repr(C)]
struct AdvancedColour2 {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    flags: u32,
    encoding: i32,
    bits: u32,
    /// 0 normal, 1 wide colours, 2 HDR.
    active: i32,
}
const GET_ADVANCED_COLOUR_2: DISPLAYCONFIG_DEVICE_INFO_TYPE = 15;
const HDR: i32 = 2;

fn hdr(target: &DISPLAYCONFIG_PATH_TARGET_INFO) -> bool {
    let header_2 = header::<AdvancedColour2>(GET_ADVANCED_COLOUR_2, target);
    let mut info = AdvancedColour2 { header: header_2, flags: 0, encoding: 0, bits: 0, active: 0 };
    // SAFETY: the header holds the structure's type and size, and it is the first field.
    if unsafe { DisplayConfigGetDeviceInfo((&raw mut info).cast()) } == 0 {
        return info.active == HDR;
    }
    // SAFETY: the structure is plain numbers, which may be zero.
    let mut info: DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO = unsafe { mem::zeroed() };
    let kind = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO;
    info.header = header::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(kind, target);
    // SAFETY: as above. The second bit of the value says whether HDR is on.
    unsafe { DisplayConfigGetDeviceInfo(&mut info.header) == 0 && info.Anonymous.value & 2 != 0 }
}

fn header<T>(
    kind: DISPLAYCONFIG_DEVICE_INFO_TYPE,
    target: &DISPLAYCONFIG_PATH_TARGET_INFO,
) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    let size = size_of::<T>() as u32;
    DISPLAYCONFIG_DEVICE_INFO_HEADER { r#type: kind, size, adapterId: target.adapterId, id: target.id }
}
