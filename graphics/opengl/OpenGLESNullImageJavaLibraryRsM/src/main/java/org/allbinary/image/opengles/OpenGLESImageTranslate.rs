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
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use super::OpenGLESImage::OpenGLESImage;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OpenGLESImageTranslate {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESImageTranslate
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESImageTranslate {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static OpenGLESImageTranslate_instance: crate::JavaStatic<Option<Rc<RefCell<dyn OpenGLESImageTranslateDyn>>>> = crate::JavaStatic::new(|| OpenGLESImageTranslate::new().map(|reference| reference as Rc<RefCell<dyn OpenGLESImageTranslateDyn>>));

impl OpenGLESImageTranslate {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn OpenGLESImageTranslateDyn>>> {
        return OpenGLESImageTranslate_instance.with(Clone::clone).clone();
    }
    

    pub fn translate(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>, mut x: f32, mut y: f32) {
        jcall!(({ let java_field = jcall!(openGLESImage).as_OpenGLESImage_mut().imageProcessor.clone(); java_field })).translate(gl.clone(), x.clone(), y.clone());
    }
    

    pub fn translate2(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>) {
    }
}
pub trait OpenGLESImageTranslateDyn: std::any::Any {
    fn as_OpenGLESImageTranslate(&self) -> &OpenGLESImageTranslate;
    fn as_OpenGLESImageTranslate_mut(&mut self) -> &mut OpenGLESImageTranslate;
    fn translate(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>, mut x: f32, mut y: f32) { OpenGLESImageTranslate::translate(self.as_OpenGLESImageTranslate_mut(), gl, openGLESImage, x, y) }
    fn translate2(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut openGLESImage: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>>) { OpenGLESImageTranslate::translate2(self.as_OpenGLESImageTranslate_mut(), gl, openGLESImage) }
}
impl OpenGLESImageTranslateDyn for OpenGLESImageTranslate {
    fn as_OpenGLESImageTranslate(&self) -> &OpenGLESImageTranslate { self }
    fn as_OpenGLESImageTranslate_mut(&mut self) -> &mut OpenGLESImageTranslate { self }
}


