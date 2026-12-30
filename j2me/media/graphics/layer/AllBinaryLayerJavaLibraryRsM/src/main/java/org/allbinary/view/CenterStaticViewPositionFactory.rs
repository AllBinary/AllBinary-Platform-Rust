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
// package org.allbinary.view
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use super::StaticViewPosition::StaticViewPosition;
use super::ViewPositionBase::ViewPositionBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CenterStaticViewPositionFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CenterStaticViewPositionFactory
impl crate::java::lang::JavaCycles::JavaTrace for CenterStaticViewPositionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl CenterStaticViewPositionFactory {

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
    

    pub fn getInstance(&mut self, mut z: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> {
        let mut displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        return StaticViewPosition::new((jcall!(displayInfoSingleton).getLastWidth() >> 1).clone(), (jcall!(displayInfoSingleton).getLastHeight() >> 1).clone(), z.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>);
    }
}
pub trait CenterStaticViewPositionFactoryDyn: std::any::Any {
    fn as_CenterStaticViewPositionFactory(&self) -> &CenterStaticViewPositionFactory;
    fn as_CenterStaticViewPositionFactory_mut(&mut self) -> &mut CenterStaticViewPositionFactory;
    fn getInstance(&mut self, mut z: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> { CenterStaticViewPositionFactory::getInstance(self.as_CenterStaticViewPositionFactory_mut(), z) }
}
impl CenterStaticViewPositionFactoryDyn for CenterStaticViewPositionFactory {
    fn as_CenterStaticViewPositionFactory(&self) -> &CenterStaticViewPositionFactory { self }
    fn as_CenterStaticViewPositionFactory_mut(&mut self) -> &mut CenterStaticViewPositionFactory { self }
}


