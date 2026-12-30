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
// package org.allbinary.emulator.device
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage;
use crate::java::lang::RuntimeException::*;
use super::TrueTypeFontUtilBase::TrueTypeFontUtilBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TrueTypeFontUtil {
    pub base: TrueTypeFontUtilBase,
    pub fontImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TrueTypeFontUtil
impl crate::java::lang::JavaCycles::JavaTrace for TrueTypeFontUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.fontImage, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.fontImage);
    }
}

pub static TrueTypeFontUtil_instance: crate::JavaStatic<Option<Rc<RefCell<TrueTypeFontUtil>>>> = crate::JavaStatic::new(|| TrueTypeFontUtil::new());

impl TrueTypeFontUtil {
    

    pub fn getInstance() -> Option<Rc<RefCell<TrueTypeFontUtil>>> {
        return TrueTypeFontUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: TrueTypeFontUtilBase::new_struct(1),
            fontImage: None,
        };
        this.fontImage = crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage_NULL_OPENGL_IMAGE.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getAsTextureSize(&mut self, mut textureSize: i32) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getCellSize(&mut self, mut cellSize: i32) -> i32 {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getFontBitmap(&mut self, mut filename: String, mut fontSize: i32, mut cellSize: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn saveFontAtlasAsFile(&mut self) {
    }
    

    pub fn getFontBitmapGL(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut filename: String, mut cellSize: i32, mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getFontWidths(&mut self, mut filename: String, mut fontSize: i32) -> Vec<i32> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
}
impl std::ops::Deref for TrueTypeFontUtil {
    type Target = TrueTypeFontUtilBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TrueTypeFontUtil {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::emulator::device::TrueTypeFontUtilBase::TrueTypeFontUtilBaseDyn for TrueTypeFontUtil {
    fn as_TrueTypeFontUtilBase(&self) -> &crate::org::allbinary::emulator::device::TrueTypeFontUtilBase::TrueTypeFontUtilBase { &self.base }
    fn as_TrueTypeFontUtilBase_mut(&mut self) -> &mut crate::org::allbinary::emulator::device::TrueTypeFontUtilBase::TrueTypeFontUtilBase { &mut self.base }
    fn getAsTextureSize(&mut self, mut textureSize: i32) -> i32 { Self::getAsTextureSize(self, textureSize) }
    fn getCellSize(&mut self, mut cellSize: i32) -> i32 { Self::getCellSize(self, cellSize) }
}


