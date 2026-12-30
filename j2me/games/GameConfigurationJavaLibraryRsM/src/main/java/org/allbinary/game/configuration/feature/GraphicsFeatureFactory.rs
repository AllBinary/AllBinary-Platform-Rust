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
// package org.allbinary.game.configuration.feature
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use super::GraphicsFeature::GraphicsFeature;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GraphicsFeatureFactory {
    pub NONE: Option<Rc<RefCell<GraphicsFeature>>>,
    pub TRANSPARENT_IMAGE_CREATION: Option<Rc<RefCell<GraphicsFeature>>>,
    pub IMAGE_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
    pub IMAGE_ROTATION_ON_THE_FLY: Option<Rc<RefCell<GraphicsFeature>>>,
    pub IMAGE_TO_ARRAY_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
    pub SPRITE_QUARTER_ROTATION_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
    pub SPRITE_FULL_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
    pub VECTOR_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
    pub VECTOR_TO_IMAGE_GRAPHICS: Option<Rc<RefCell<GraphicsFeature>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GraphicsFeatureFactory
impl crate::java::lang::JavaCycles::JavaTrace for GraphicsFeatureFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TRANSPARENT_IMAGE_CREATION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_GRAPHICS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_ROTATION_ON_THE_FLY, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.IMAGE_TO_ARRAY_GRAPHICS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPRITE_QUARTER_ROTATION_GRAPHICS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPRITE_FULL_GRAPHICS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.VECTOR_GRAPHICS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.VECTOR_TO_IMAGE_GRAPHICS, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TRANSPARENT_IMAGE_CREATION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_GRAPHICS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_ROTATION_ON_THE_FLY);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.IMAGE_TO_ARRAY_GRAPHICS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPRITE_QUARTER_ROTATION_GRAPHICS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPRITE_FULL_GRAPHICS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.VECTOR_GRAPHICS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.VECTOR_TO_IMAGE_GRAPHICS);
    }
}

pub static GraphicsFeatureFactory_instance: crate::JavaStatic<Option<Rc<RefCell<GraphicsFeatureFactory>>>> = crate::JavaStatic::new(|| GraphicsFeatureFactory::new());

impl GraphicsFeatureFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GraphicsFeatureFactory>>> {
        return GraphicsFeatureFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            NONE: None,
            TRANSPARENT_IMAGE_CREATION: None,
            IMAGE_GRAPHICS: None,
            IMAGE_ROTATION_ON_THE_FLY: None,
            IMAGE_TO_ARRAY_GRAPHICS: None,
            SPRITE_QUARTER_ROTATION_GRAPHICS: None,
            SPRITE_FULL_GRAPHICS: None,
            VECTOR_GRAPHICS: None,
            VECTOR_TO_IMAGE_GRAPHICS: None,
        };
        this.NONE = GraphicsFeature::new(({ let java_field = jcall!(StringUtil::getInstance()).NULL_STRING.clone(); java_field }).clone());
        this.TRANSPARENT_IMAGE_CREATION = GraphicsFeature::new(String::from("Transparent Image Creation"));
        this.IMAGE_GRAPHICS = GraphicsFeature::new(String::from("Image Graphics"));
        this.IMAGE_ROTATION_ON_THE_FLY = GraphicsFeature::new(String::from("Image Rotated On The Fly"));
        this.IMAGE_TO_ARRAY_GRAPHICS = GraphicsFeature::new(String::from("Image To Array Graphics"));
        this.SPRITE_QUARTER_ROTATION_GRAPHICS = GraphicsFeature::new(String::from("Sprite Quarter Rotation Graphics"));
        this.SPRITE_FULL_GRAPHICS = GraphicsFeature::new(String::from("Sprite Full Rotation Graphics"));
        this.VECTOR_GRAPHICS = GraphicsFeature::new(String::from("BasicArrayList Graphics"));
        this.VECTOR_TO_IMAGE_GRAPHICS = GraphicsFeature::new(String::from("BasicArrayList To Image Graphics"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

