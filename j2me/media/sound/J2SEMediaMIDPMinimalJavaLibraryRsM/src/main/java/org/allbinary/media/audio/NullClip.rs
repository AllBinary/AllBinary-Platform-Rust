// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::IOException::IOException;
use crate::javax::sound::sampled::AudioFormat::AudioFormat;
use crate::javax::sound::sampled::AudioInputStream::AudioInputStream;
use crate::javax::sound::sampled::BooleanControl::BooleanControl;
use crate::javax::sound::sampled::Clip::Clip;
use crate::javax::sound::sampled::Control::Control;
use crate::javax::sound::sampled::Control::Type;
use crate::javax::sound::sampled::DataLine::Info;
use crate::javax::sound::sampled::LineListener::LineListener;
use crate::javax::sound::sampled::LineUnavailableException::LineUnavailableException;
use super::NullJ2SEControl::NullJ2SEControl;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullClip {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullClip
impl crate::java::lang::JavaCycles::JavaTrace for NullClip {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static NullClip_NULL_CONTROL: crate::JavaStatic<Option<Rc<RefCell<NullJ2SEControl>>>> = crate::JavaStatic::new(|| NullJ2SEControl::new(({ let java_field = jcall!(unsafe { crate::javax::sound::sampled::BooleanControl::BooleanControl_Type.clone() }).MUTE.clone(); java_field }).clone()));
impl Clip for NullClip {
    fn addLineListener(&mut self, mut listener: Option<Rc<RefCell<dyn LineListener>>>) { Self::addLineListener(self, listener) }
    fn available(&mut self) -> i32 { Self::available(self) }
    fn close(&mut self) { Self::close(self) }
    fn drain(&mut self) { Self::drain(self) }
    fn flush(&mut self) { Self::flush(self) }
    fn getBufferSize(&mut self) -> i32 { Self::getBufferSize(self) }
    fn getControl(&mut self, mut control: Option<Rc<RefCell<Type>>>) -> Option<Rc<RefCell<dyn crate::javax::sound::sampled::Control::ControlDyn>>> { Self::getControl(self, control) }
    fn getControls(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::javax::sound::sampled::Control::ControlDyn>>>> { Self::getControls(self) }
    fn getFormat(&mut self) -> Option<Rc<RefCell<AudioFormat>>> { Self::getFormat(self) }
    fn getFrameLength(&mut self) -> i32 { Self::getFrameLength(self) }
    fn getFramePosition(&mut self) -> i32 { Self::getFramePosition(self) }
    fn getLevel(&mut self) -> f32 { Self::getLevel(self) }
    fn getLineInfo(&mut self) -> Option<Rc<RefCell<Info>>> { Self::getLineInfo(self) }
    fn getLongFramePosition(&mut self) -> i64 { Self::getLongFramePosition(self) }
    fn getMicrosecondLength(&mut self) -> i64 { Self::getMicrosecondLength(self) }
    fn getMicrosecondPosition(&mut self) -> i64 { Self::getMicrosecondPosition(self) }
    fn isActive(&mut self) -> bool { Self::isActive(self) }
    fn isControlSupported(&mut self, mut control: Option<Rc<RefCell<Type>>>) -> bool { Self::isControlSupported(self, control) }
    fn isOpen(&mut self) -> bool { Self::isOpen(self) }
    fn isRunning(&mut self) -> bool { Self::isRunning(self) }
    fn r#loop(&mut self, mut count: i32) { Self::r#loop(self, count) }
    fn open(&mut self) { Self::open(self) }
    fn open1(&mut self, mut stream: Option<Rc<RefCell<AudioInputStream>>>) { Self::open1(self, stream) }
    fn open4(&mut self, mut format: Option<Rc<RefCell<AudioFormat>>>, mut data: Vec<i8>, mut offset: i32, mut bufferSize: i32) { Self::open4(self, format, data, offset, bufferSize) }
    fn removeLineListener(&mut self, mut listener: Option<Rc<RefCell<dyn LineListener>>>) { Self::removeLineListener(self, listener) }
    fn setFramePosition(&mut self, mut frames: i32) { Self::setFramePosition(self, frames) }
    fn setLoopPoints(&mut self, mut start: i32, mut end: i32) { Self::setLoopPoints(self, start, end) }
    fn setMicrosecondPosition(&mut self, mut microseconds: i64) { Self::setMicrosecondPosition(self, microseconds) }
    fn start(&mut self) { Self::start(self) }
    fn stop(&mut self) { Self::stop(self) }
}

impl NullClip {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws LineUnavailableException
    pub fn open4(&mut self, mut format: Option<Rc<RefCell<AudioFormat>>>, mut data: Vec<i8>, mut offset: i32, mut bufferSize: i32) {
    }
    

    // throws LineUnavailableException, IOException
    // Java overloaded method: Rust needs a different name
    pub fn open1(&mut self, mut stream: Option<Rc<RefCell<AudioInputStream>>>) {
    }
    

    pub fn getFrameLength(&mut self) -> i32 {
        return 0;
    }
    

    pub fn getMicrosecondLength(&mut self) -> i64 {
        return 0_i64;
    }
    

    pub fn setFramePosition(&mut self, mut frames: i32) {
    }
    

    pub fn setMicrosecondPosition(&mut self, mut microseconds: i64) {
    }
    

    pub fn setLoopPoints(&mut self, mut start: i32, mut end: i32) {
    }
    

    pub fn r#loop(&mut self, mut count: i32) {
    }
    

    pub fn drain(&mut self) {
    }
    

    pub fn flush(&mut self) {
    }
    

    pub fn start(&mut self) {
    }
    

    pub fn stop(&mut self) {
    }
    

    pub fn isRunning(&mut self) -> bool {
        return false;
    }
    

    pub fn isActive(&mut self) -> bool {
        return false;
    }
    

    pub fn getFormat(&mut self) -> Option<Rc<RefCell<AudioFormat>>> {
        return crate::org::allbinary::media::audio::NullAudioFormat::NullAudioFormat_NULL_AUDIO_FORMAT.with(Clone::clone).clone();
    }
    

    pub fn getBufferSize(&mut self) -> i32 {
        return 0;
    }
    

    pub fn available(&mut self) -> i32 {
        return 0;
    }
    

    pub fn getFramePosition(&mut self) -> i32 {
        return 0;
    }
    

    pub fn getLongFramePosition(&mut self) -> i64 {
        return 0_i64;
    }
    

    pub fn getMicrosecondPosition(&mut self) -> i64 {
        return 0_i64;
    }
    

    pub fn getLevel(&mut self) -> f32 {
        return 0.0_f32;
    }
    

    pub fn getLineInfo(&mut self) -> Option<Rc<RefCell<Info>>> {
        return Info::new(std::any::type_name::<Self>(), crate::org::allbinary::media::audio::NullAudioFormat::NullAudioFormat_NULL_AUDIO_FORMAT.with(Clone::clone).clone());
    }
    

    // throws LineUnavailableException
    // Java overloaded method: Rust needs a different name
    pub fn open(&mut self) {
    }
    

    pub fn close(&mut self) {
    }
    

    pub fn isOpen(&mut self) -> bool {
        return false;
    }
    

    pub fn getControls(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::javax::sound::sampled::Control::ControlDyn>>>> {
        return vec![None; (0) as usize];
    }
    

    pub fn isControlSupported(&mut self, mut control: Option<Rc<RefCell<Type>>>) -> bool {
        return false;
    }
    

    pub fn getControl(&mut self, mut control: Option<Rc<RefCell<Type>>>) -> Option<Rc<RefCell<dyn crate::javax::sound::sampled::Control::ControlDyn>>> {
        return NullClip_NULL_CONTROL.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::sound::sampled::Control::ControlDyn>>);
    }
    

    pub fn addLineListener(&mut self, mut listener: Option<Rc<RefCell<dyn LineListener>>>) {
    }
    

    pub fn removeLineListener(&mut self, mut listener: Option<Rc<RefCell<dyn LineListener>>>) {
    }
}

