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
// package org.allbinary.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::displayable::CanvasStrings::CanvasStrings;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Layer {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub width: i32,
    pub height: i32,
    pub visible: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Layer
impl crate::java::lang::JavaCycles::JavaTrace for Layer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

pub static Layer_ID: crate::JavaStatic<Option<i32>> = crate::JavaStatic::new(|| jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0));

impl Layer {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut width: i32, mut height: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(width, height);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut width: i32, mut height: i32) {
        let this: &mut Self = self;
        this.logUtil = LogUtil::getInstance();
        this.z = 3;
        this.visible = true;
        { let java_arguments = (width.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::setLayerWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (height.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::setLayerHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut width: i32, mut height: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(width, height);
        this
    }
    

    pub fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) {
        self.x = x.clone();
        self.y = y.clone();
        self.z = z.clone();
    }
    

    pub fn moveDXY(&mut self, mut dx: i32, mut dy: i32) {
        self.x += dx.clone();
        self.y += dy.clone();
    }
    

    pub fn moveDXYZ(&mut self, mut dx: i32, mut dy: i32, mut dz: i32) {
        self.x += dx.clone();
        self.y += dy.clone();
        self.z += dz.clone();
    }
    

    pub fn getXP(&mut self) -> i32 {
        return self.x.clone();
    }
    

    pub fn getYP(&mut self) -> i32 {
        return self.y.clone();
    }
    

    pub fn getZP(&mut self) -> i32 {
        return self.z.clone();
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return self.width.clone();
    }
    

    pub fn getHeight(&mut self) -> i32 {
        return self.height.clone();
    }
    

    pub fn getDepth(&mut self) -> i64 {
        return 0_i64;
    }
    

    pub fn setVisible(&mut self, mut visible: bool) {
        self.visible = visible.clone();
    }
    

    pub fn isVisible(&mut self) -> bool {
        return self.visible.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut canvasStrings: Option<Rc<RefCell<CanvasStrings>>> = CanvasStrings::getInstance();
        jcall!(self.logUtil).putF(({ let java_field = jcall!(commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(canvasStrings).PAINT.clone(); java_field }).clone());
    }
    

    pub fn setLayerWidth(&mut self, mut width: i32) {
        if width < 0 {
            panic!("{:?}", format!("{}: {:?}", "IllegalArgumentException", ()));
        }
        self.width = width.clone();
    }
    

    pub fn setLayerHeight(&mut self, mut height: i32) {
        if height < 0 {
            panic!("{:?}", format!("{}: {:?}", "IllegalArgumentException", ()));
        }
        self.height = height.clone();
    }
    

    pub fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            x: 0,
            y: 0,
            z: 0,
            width: 0,
            height: 0,
            visible: false,
        }
    }
}
pub trait LayerDyn: std::any::Any {
    fn as_Layer(&self) -> &Layer;
    fn as_Layer_mut(&mut self) -> &mut Layer;
    fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) { Layer::setPosition(self.as_Layer_mut(), x, y, z) }
    fn moveDXY(&mut self, mut dx: i32, mut dy: i32) { Layer::moveDXY(self.as_Layer_mut(), dx, dy) }
    fn moveDXYZ(&mut self, mut dx: i32, mut dy: i32, mut dz: i32) { Layer::moveDXYZ(self.as_Layer_mut(), dx, dy, dz) }
    fn getXP(&mut self) -> i32 { Layer::getXP(self.as_Layer_mut()) }
    fn getYP(&mut self) -> i32 { Layer::getYP(self.as_Layer_mut()) }
    fn getZP(&mut self) -> i32 { Layer::getZP(self.as_Layer_mut()) }
    fn getWidth(&mut self) -> i32 { Layer::getWidth(self.as_Layer_mut()) }
    fn getHeight(&mut self) -> i32 { Layer::getHeight(self.as_Layer_mut()) }
    fn getDepth(&mut self) -> i64 { Layer::getDepth(self.as_Layer_mut()) }
    fn setVisible(&mut self, mut visible: bool) { Layer::setVisible(self.as_Layer_mut(), visible) }
    fn isVisible(&mut self) -> bool { Layer::isVisible(self.as_Layer_mut()) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Layer::paint(self.as_Layer_mut(), graphics) }
    fn setLayerWidth(&mut self, mut width: i32) { Layer::setLayerWidth(self.as_Layer_mut(), width) }
    fn setLayerHeight(&mut self, mut height: i32) { Layer::setLayerHeight(self.as_Layer_mut(), height) }
    fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) { Layer::toStringAppend(self.as_Layer_mut(), stringBuffer) }
}
impl LayerDyn for Layer {
    fn as_Layer(&self) -> &Layer { self }
    fn as_Layer_mut(&mut self) -> &mut Layer { self }
}


