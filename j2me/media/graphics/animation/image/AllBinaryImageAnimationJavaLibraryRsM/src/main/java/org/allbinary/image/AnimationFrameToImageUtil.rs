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
// package org.allbinary.image
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::animation::Animation::Animation;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AnimationFrameToImageUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AnimationFrameToImageUtil
impl crate::java::lang::JavaCycles::JavaTrace for AnimationFrameToImageUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static AnimationFrameToImageUtil_instance: crate::JavaStatic<Option<Rc<RefCell<AnimationFrameToImageUtil>>>> = crate::JavaStatic::new(|| AnimationFrameToImageUtil::new());

impl AnimationFrameToImageUtil {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<AnimationFrameToImageUtil>>> {
        return AnimationFrameToImageUtil_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn getInstanceTranslate(&mut self, mut width: i32, mut height: i32, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(GameFeatureImageCacheFactory::GameFeatureImageCacheFactory::getInstance()).get({ let java_argument = { let java_type: &str = &std::any::type_name_of_val(&AnimationFrameToImageUtil_instance.with(Clone::clone)); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }; java_argument }, ((width * 3) >> 1).clone(), ((height * 3) >> 1).clone());
        let mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>> = jcall!(image).getGraphics();
        let mut tranlateX: i32 = (width >> 2);
        let mut tranlateY: i32 = (height >> 2);
        jcall!(graphics).translate(tranlateX.clone(), tranlateY.clone());
        { let java_arguments = (graphics.clone(), 0, 0,); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!(animationInterface), java_arguments.0, java_arguments.1, java_arguments.2) };
        jcall!(graphics).translate(-tranlateX, -tranlateY);
        return image.clone();
    }
    

    // throws Exception
    pub fn getInstanceWH(&mut self, mut width: i32, mut height: i32, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) -> Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> {
        let mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>> = jcall!(GameFeatureImageCacheFactory::GameFeatureImageCacheFactory::getInstance()).get({ let java_argument = { let java_type: &str = &std::any::type_name_of_val(&AnimationFrameToImageUtil_instance.with(Clone::clone)); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } }; java_argument }, width.clone(), height.clone());
        let mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>> = jcall!(image).getGraphics();
        { let java_arguments = (graphics.clone(), 0, 0,); crate::org::allbinary::animation::Animation::AnimationDyn::paintXY(jcall!(animationInterface), java_arguments.0, java_arguments.1, java_arguments.2) };
        return image.clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

