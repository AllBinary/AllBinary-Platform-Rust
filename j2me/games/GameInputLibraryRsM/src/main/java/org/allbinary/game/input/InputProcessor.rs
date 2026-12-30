//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use super::GameInputStrings::GameInputStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InputProcessor {
    pub gameInputStrings: Option<Rc<RefCell<GameInputStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InputProcessor
impl crate::java::lang::JavaCycles::JavaTrace for InputProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInputStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInputStrings);
    }
}


impl InputProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            gameInputStrings: None,
        };
        this.gameInputStrings = GameInputStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) {
    }
    

    pub fn keyReleasedByDevice(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) {
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            gameInputStrings: None,
        }
    }
}
pub trait InputProcessorDyn: std::any::Any {
    fn as_InputProcessor(&self) -> &InputProcessor;
    fn as_InputProcessor_mut(&mut self) -> &mut InputProcessor;
    fn keyPressedByDevice(&mut self, mut keyCode: i32, mut deviceId: i32) { InputProcessor::keyPressedByDevice(self.as_InputProcessor_mut(), keyCode, deviceId) }
    fn keyReleasedByDevice(&mut self, mut canvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>, mut keyCode: i32, mut deviceId: i32) { InputProcessor::keyReleasedByDevice(self.as_InputProcessor_mut(), canvas, keyCode, deviceId) }
}
impl InputProcessorDyn for InputProcessor {
    fn as_InputProcessor(&self) -> &InputProcessor { self }
    fn as_InputProcessor_mut(&mut self) -> &mut InputProcessor { self }
}


