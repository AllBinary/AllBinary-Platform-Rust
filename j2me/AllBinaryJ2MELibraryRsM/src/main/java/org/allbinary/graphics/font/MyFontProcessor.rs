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
// package org.allbinary.graphics.font
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MyFontProcessor {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MyFontProcessor
impl crate::java::lang::JavaCycles::JavaTrace for MyFontProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static MyFontProcessor_instance: crate::JavaStatic<Option<Rc<RefCell<dyn MyFontProcessorDyn>>>> = crate::JavaStatic::new(|| MyFontProcessor::new().map(|reference| reference as Rc<RefCell<dyn MyFontProcessorDyn>>));

impl MyFontProcessor {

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
    

    pub fn defaultCharWidth(mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>) -> i32 {
        return crate::javax::microedition::lcdui::Font::Font::charWidthOnReference((font).clone(), 'C');
    }
    

    pub fn defaultStringWidth(mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>>, mut size: i32) -> i32 {
        return MyFontProcessor::defaultCharWidth(font.clone()) * size;
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn MyFontProcessorDyn>>> {
        return MyFontProcessor_instance.with(Clone::clone).clone();
    }
    

    pub fn process(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait MyFontProcessorDyn: std::any::Any {
    fn as_MyFontProcessor(&self) -> &MyFontProcessor;
    fn as_MyFontProcessor_mut(&mut self) -> &mut MyFontProcessor;
    fn process(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { MyFontProcessor::process(self.as_MyFontProcessor_mut(), graphics) }
}
impl MyFontProcessorDyn for MyFontProcessor {
    fn as_MyFontProcessor(&self) -> &MyFontProcessor { self }
    fn as_MyFontProcessor_mut(&mut self) -> &mut MyFontProcessor { self }
}


