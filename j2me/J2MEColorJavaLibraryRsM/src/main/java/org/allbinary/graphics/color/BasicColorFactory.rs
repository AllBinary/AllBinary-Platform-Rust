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
// package org.allbinary.graphics.color
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::jsinterop::annotations::JsMethod;
use crate::jsinterop::annotations::JsProperty;
use super::BasicColor::BasicColor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicColorFactory {
    pub NULL_COLOR: Option<Rc<RefCell<BasicColor>>>,
    pub TAN: Option<Rc<RefCell<BasicColor>>>,
    pub SKIN_PINK: Option<Rc<RefCell<BasicColor>>>,
    pub RED: Option<Rc<RefCell<BasicColor>>>,
    pub LIGHT_RED: Option<Rc<RefCell<BasicColor>>>,
    pub DARK_GREEN: Option<Rc<RefCell<BasicColor>>>,
    pub GREEN: Option<Rc<RefCell<BasicColor>>>,
    pub LIGHT_GREEN: Option<Rc<RefCell<BasicColor>>>,
    pub PURPLE: Option<Rc<RefCell<BasicColor>>>,
    pub BLUE: Option<Rc<RefCell<BasicColor>>>,
    pub LIGHT_BLUE: Option<Rc<RefCell<BasicColor>>>,
    pub VERY_LIGHT_BLUE: Option<Rc<RefCell<BasicColor>>>,
    pub PUCE: Option<Rc<RefCell<BasicColor>>>,
    pub AQUA: Option<Rc<RefCell<BasicColor>>>,
    pub YELLOW: Option<Rc<RefCell<BasicColor>>>,
    pub PINK: Option<Rc<RefCell<BasicColor>>>,
    pub BLACK: Option<Rc<RefCell<BasicColor>>>,
    pub GREY: Option<Rc<RefCell<BasicColor>>>,
    pub LIGHT_GREY: Option<Rc<RefCell<BasicColor>>>,
    pub DARK_GREY: Option<Rc<RefCell<BasicColor>>>,
    pub ORANGE: Option<Rc<RefCell<BasicColor>>>,
    pub BROWN: Option<Rc<RefCell<BasicColor>>>,
    pub WHITE: Option<Rc<RefCell<BasicColor>>>,
    pub TRANSPARENT_COLOR: Option<Rc<RefCell<BasicColor>>>,
    pub TRANSPARENT_GREY: Option<Rc<RefCell<BasicColor>>>,
    pub TRANSPARENT_BLACK: Option<Rc<RefCell<BasicColor>>>,
    pub TRANSPARENT_RED: Option<Rc<RefCell<BasicColor>>>,
    pub CLEAR_COLOR: Option<Rc<RefCell<BasicColor>>>,
    pub BORDER_COLOR: Option<Rc<RefCell<BasicColor>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicColorFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicColorFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_COLOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TAN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SKIN_PINK, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RED, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIGHT_RED, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DARK_GREEN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.GREEN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIGHT_GREEN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PURPLE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BLUE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIGHT_BLUE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.VERY_LIGHT_BLUE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PUCE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.AQUA, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.YELLOW, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PINK, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BLACK, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.GREY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIGHT_GREY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DARK_GREY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ORANGE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BROWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.WHITE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TRANSPARENT_COLOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TRANSPARENT_GREY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TRANSPARENT_BLACK, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TRANSPARENT_RED, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.CLEAR_COLOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BORDER_COLOR, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_COLOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TAN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SKIN_PINK);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RED);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIGHT_RED);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DARK_GREEN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.GREEN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIGHT_GREEN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PURPLE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BLUE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIGHT_BLUE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.VERY_LIGHT_BLUE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PUCE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.AQUA);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.YELLOW);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PINK);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BLACK);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.GREY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIGHT_GREY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DARK_GREY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ORANGE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BROWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.WHITE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TRANSPARENT_COLOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TRANSPARENT_GREY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TRANSPARENT_BLACK);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TRANSPARENT_RED);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.CLEAR_COLOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BORDER_COLOR);
    }
}

pub static BasicColorFactory_instance: crate::JavaStatic<Option<Rc<RefCell<BasicColorFactory>>>> = crate::JavaStatic::new(|| BasicColorFactory::new());

impl BasicColorFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            NULL_COLOR: None,
            TAN: None,
            SKIN_PINK: None,
            RED: None,
            LIGHT_RED: None,
            DARK_GREEN: None,
            GREEN: None,
            LIGHT_GREEN: None,
            PURPLE: None,
            BLUE: None,
            LIGHT_BLUE: None,
            VERY_LIGHT_BLUE: None,
            PUCE: None,
            AQUA: None,
            YELLOW: None,
            PINK: None,
            BLACK: None,
            GREY: None,
            LIGHT_GREY: None,
            DARK_GREY: None,
            ORANGE: None,
            BROWN: None,
            WHITE: None,
            TRANSPARENT_COLOR: None,
            TRANSPARENT_GREY: None,
            TRANSPARENT_BLACK: None,
            TRANSPARENT_RED: None,
            CLEAR_COLOR: None,
            BORDER_COLOR: None,
        };
        this.NULL_COLOR = this.createInstanceARGB(255, 255, 255, 255, String::from("null color"));
        this.TAN = this.createInstance(0xE9D8B5);
        this.SKIN_PINK = this.createInstance(0xFDCECE);
        this.RED = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0xFF0000, String::from("red"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.LIGHT_RED = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0xFFA0A0, String::from("light red"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.DARK_GREEN = this.createInstance(0x00FF00);
        this.GREEN = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0x00DD00, String::from("green"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.LIGHT_GREEN = this.createInstance(0x007700);
        this.PURPLE = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0x400040, String::from("purple"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.BLUE = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0x0000FF, String::from("blue"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.LIGHT_BLUE = this.createInstance(0x00aaff);
        this.VERY_LIGHT_BLUE = this.createInstance(0x000033);
        this.PUCE = this.createInstance(0xFF00AA);
        this.AQUA = this.createInstance(0x00FFFF);
        this.YELLOW = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0xFFFF00, String::from("yellow"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.PINK = this.createInstance(0xFF00FF);
        this.BLACK = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0x000000, String::from("black"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.GREY = { let java_arguments = (({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), 0xAAAAAA, String::from("grey"),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.LIGHT_GREY = this.createInstance(0xC0C0C0);
        this.DARK_GREY = this.createInstance(0x404040);
        this.ORANGE = this.createInstance(0xe07718);
        this.BROWN = this.createInstance(0x956B00);
        this.WHITE = this.createInstance(0xFFFFFF);
        this.TRANSPARENT_COLOR = { let java_arguments = (0x00000000, 0x000000, ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.TRANSPARENT_GREY = { let java_arguments = (0x52000000, 0xECECEC, ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.TRANSPARENT_BLACK = { let java_arguments = (0x52000000, 0x000000, ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.TRANSPARENT_RED = { let java_arguments = (0x52000000, 0xFF0000, ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(),); this.createInstanceAN(java_arguments.0, java_arguments.1, java_arguments.2) };
        this.CLEAR_COLOR = this.BLACK.clone();
        this.BORDER_COLOR = this.WHITE.clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicColorFactory>>> {
        return BasicColorFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn createInstance(&mut self, mut value: i32) -> Option<Rc<RefCell<BasicColor>>> {
        return BasicColor::new(({ let java_field = jcall!(BasicColorUtil::BasicColorUtil::getInstance()).ALPHA.clone(); java_field }).clone(), value.clone(), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone());
    }
    

    pub fn createInstanceA(&mut self, mut alphaValue: i32, mut value: i32) -> Option<Rc<RefCell<BasicColor>>> {
        return BasicColor::new(alphaValue.clone(), value.clone(), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone());
    }
    

    pub fn createInstanceAN(&mut self, mut alphaValue: i32, mut value: i32, mut name: String) -> Option<Rc<RefCell<BasicColor>>> {
        return BasicColor::new(alphaValue.clone(), value.clone(), name.clone());
    }
    

    pub fn createInstanceARGB(&mut self, mut alphaValue: i32, mut r: i32, mut g: i32, mut b: i32, mut name: String) -> Option<Rc<RefCell<BasicColor>>> {
        let mut ALPHA_MASK: i32 = 0xFF000000_u32 as i32;
        return BasicColor::new(alphaValue.clone(), ((alphaValue << 24) & ALPHA_MASK) + ((r << 16) & 0x00FF0000) + ((g << 8) & 0x0000FF00) + (b & 0x000000FF), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone());
    }
}

