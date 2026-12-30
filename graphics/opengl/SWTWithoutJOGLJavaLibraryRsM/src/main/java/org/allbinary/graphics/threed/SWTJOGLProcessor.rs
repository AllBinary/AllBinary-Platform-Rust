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
// package org.allbinary.graphics.threed
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::midlet::MIDlet::MIDlet;
use crate::java::lang::RuntimeException::*;
use super::GLHolder::GLHolder;
use super::RatioProcessor::RatioProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//SWTWithoutJOGL
pub struct SWTJOGLProcessor {
    pub glHolder: Option<Rc<RefCell<GLHolder>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SWTJOGLProcessor
impl crate::java::lang::JavaCycles::JavaTrace for SWTJOGLProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.glHolder, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.glHolder);
    }
}

pub static SWTJOGLProcessor_instance: crate::JavaStatic<Option<Rc<RefCell<SWTJOGLProcessor>>>> = crate::JavaStatic::new(|| SWTJOGLProcessor::new());
impl Runnable for SWTJOGLProcessor {
    fn run(&mut self) { Self::run(self) }
}

impl SWTJOGLProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            glHolder: None,
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        { let this = Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())));
        jcall!(this).glHolder = SWTJOGLProcessorAnonymous1::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone()).map(|reference| Rc::new(RefCell::new(Rc::try_unwrap(reference).ok().expect("new object is not shared").into_inner().base)));
        this }
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<SWTJOGLProcessor>>> {
        return SWTJOGLProcessor_instance.with(Clone::clone).clone();
    }
    

    pub fn init(&mut self, mut display: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut comp: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    pub fn isHolderCreated(&mut self) -> bool {
        return ({ let java_field = jcall!(self.glHolder).isCreated.clone(); java_field }).clone();
    }
    

    pub fn setRenderer(&mut self, mut renderer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    pub fn isJOGL(&mut self) -> bool {
        return false;
    }
    

    pub fn createSurface(&mut self) {
    }
    

    pub fn onSurfaceCreated(&mut self) {
    }
    

    pub fn onSurfaceChangedForEvent(&mut self, mut event: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
    }
    

    pub fn onSurfaceChanged(&mut self) {
    }
    

    pub fn onSurfaceChangedWH(&mut self, mut width: i32, mut height: i32) {
    }
    

    pub fn addListener(&mut self) {
    }
    

    pub fn addListeners(&mut self, mut midlet: Option<Rc<RefCell<dyn crate::javax::microedition::midlet::MIDlet::MIDletDyn>>>) {
    }
    

    pub fn run(&mut self) {
    }
    

    pub fn clear(&mut self) {
    }
    

    pub fn setCustom(&mut self, mut width: i32, mut height: i32, mut ratio: f32) {
    }
    

    pub fn setRatioProcessor(&mut self, mut ratioProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::threed::RatioProcessor::RatioProcessorDyn>>>) {
    }
    

    pub fn charWidth(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut ch: char) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn charsWidth(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut ch: Vec<char>, mut offset: i32, mut length: i32) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn stringWidth(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut str: String) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn substringWidth(&mut self, mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut str: String, mut offset: i32, mut len: i32) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
}

pub struct SWTJOGLProcessorAnonymous1 {
    pub base: GLHolder,
    pub jouter: *mut SWTJOGLProcessor,
    pub jouter_rc: Option<Rc<RefCell<SWTJOGLProcessor>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of SWTJOGLProcessorAnonymous1
impl crate::java::lang::JavaCycles::JavaTrace for SWTJOGLProcessorAnonymous1 {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.jouter_rc, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.jouter_rc);
    }
}


impl SWTJOGLProcessorAnonymous1 {

    pub fn new_struct(jouter: *mut SWTJOGLProcessor, jouter_rc: Option<Rc<RefCell<SWTJOGLProcessor>>>) -> Self {
        let mut this = Self {
            base: GLHolder::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut SWTJOGLProcessor, jouter_rc: Option<Rc<RefCell<SWTJOGLProcessor>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn run(&mut self, mut renderer: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        }
}
impl std::ops::Deref for SWTJOGLProcessorAnonymous1 {
    type Target = GLHolder;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SWTJOGLProcessorAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



