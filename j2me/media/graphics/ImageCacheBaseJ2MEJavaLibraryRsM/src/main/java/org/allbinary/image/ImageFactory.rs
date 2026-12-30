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
// package org.allbinary.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::io::InputStream::InputStream;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::MIDPUtil::MIDPUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//ImageCacheBaseJavaLibrary - J2ME
pub struct ImageFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ImageFactory
impl crate::java::lang::JavaCycles::JavaTrace for ImageFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ImageFactory_instance: crate::JavaStatic<Option<Rc<RefCell<ImageFactory>>>> = crate::JavaStatic::new(|| ImageFactory::new());

impl ImageFactory {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<ImageFactory>>> {
        return ImageFactory_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn createImageUrl(&mut self, mut url: String) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return Image::createImage(url.clone());
    }
    

    // throws Exception
    pub fn createImage(&mut self, mut caller: String, mut width: i32, mut height: i32) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return jcall!(MIDPUtil::getInstance()).createImageWH(width.clone(), height.clone());
    }
    

    // throws Exception
    pub fn createImageFromInputStream2(&mut self, mut key: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(MIDPUtil::getInstance()).createImageFromInputStream(inputStream.clone());
        return image.clone();
    }
    

    // throws Exception
    // Java overloaded method: Rust needs a different name
    pub fn createImageFromInputStream(&mut self, mut inputStream: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        return jcall!(MIDPUtil::getInstance()).createImageFromInputStream(inputStream.clone());
    }
}

