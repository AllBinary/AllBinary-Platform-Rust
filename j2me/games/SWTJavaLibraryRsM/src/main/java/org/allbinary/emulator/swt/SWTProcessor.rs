// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
//  
// By agreeing to this license you and any business entity you represent are 
// legally bound to the AllBinary Open License Version 1 legal agreement. 
//  
// You may obtain the AllBinary Open License Version 1 legal agreement from 
// AllBinary or the root directory of AllBinary's AllBinary Platform repository. 
//  
// Created By: Travis Berthelot 
//   
// Generated Code Do Not Modify
// package org.allbinary.emulator.swt
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::org::allbinary::thread::NullRunnable::NullRunnable;
use crate::org::eclipse::swt::widgets::Display::Display;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SWTProcessor {
    pub runnable: Option<Rc<RefCell<dyn Runnable>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SWTProcessor
impl crate::java::lang::JavaCycles::JavaTrace for SWTProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.runnable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.runnable);
    }
}

pub static SWTProcessor_instance: crate::JavaStatic<Option<Rc<RefCell<dyn SWTProcessorDyn>>>> = crate::JavaStatic::new(|| SWTProcessor::new().map(|reference| reference as Rc<RefCell<dyn SWTProcessorDyn>>));

impl SWTProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn SWTProcessorDyn>>> {
        return SWTProcessor_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            runnable: None,
        };
        this.runnable = NullRunnable::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::Runnable>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn process(&mut self, mut display: Option<Rc<RefCell<Display>>>) {
        { let display = (display).clone();
                    let pending = { let mut device = display.as_ref().expect("null display").borrow_mut(); device.checkDevice(); let pending = device.runMessages && device.getMessageCount() != 0; if !pending { device.sendSleepEvent(); } pending };
                    if !pending {
                        #[cfg(windows)] {
                            #[link(name = "user32")]
                            extern "system" { fn MsgWaitForMultipleObjectsEx(count: u32, handles: *const usize, timeout: u32, mask: u32, flags: u32) -> u32; }
                            crate::java::lang::JavaLock::unlocked(|| unsafe { MsgWaitForMultipleObjectsEx(0, std::ptr::null(), u32::MAX, 0x04ff, 4) });
                        }
                        #[cfg(not(windows))] crate::java::lang::JavaLock::sleep(10);
                        jcall!(display).sendWakeupEvent();
                    } true };
    }
}
pub trait SWTProcessorDyn: std::any::Any {
    fn as_SWTProcessor(&self) -> &SWTProcessor;
    fn as_SWTProcessor_mut(&mut self) -> &mut SWTProcessor;
    fn process(&mut self, mut display: Option<Rc<RefCell<Display>>>) { SWTProcessor::process(self.as_SWTProcessor_mut(), display) }
}
impl SWTProcessorDyn for SWTProcessor {
    fn as_SWTProcessor(&self) -> &SWTProcessor { self }
    fn as_SWTProcessor_mut(&mut self) -> &mut SWTProcessor { self }
}


