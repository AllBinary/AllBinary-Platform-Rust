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
// package org.allbinary.game.configuration.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::resource::ResourceLoadingLevel::ResourceLoadingLevel;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameInitializedEvent {
    pub base: AllBinaryEventObject,
    pub resourceLoadingLevel: Option<Rc<RefCell<ResourceLoadingLevel>>>,
    pub level: i32,
}


impl GameInitializedEvent {
    

    pub fn new_struct(mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Self {
        let mut this = Self {
            base: AllBinaryEventObject::new_struct(crate::java_into_object(anyType.clone())),
            resourceLoadingLevel: None,
            level: 0,
        };
        this.resourceLoadingLevel = ({ let java_field = jcall!(ResourceLoadingLevelFactory::getInstance()).LEVEL.clone(); java_field }).clone();
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(anyType))))
    }
    

    pub fn setLevel(&mut self, mut level: i32) {
        self.level = level.clone();
        self.resourceLoadingLevel = { let java_value = (({ let java_field = jcall!(ResourceLoadingLevelFactory::getInstance()).LEVEL.clone(); java_field })).clone(); java_value }.clone();
    }
    

    pub fn getLevel(&mut self) -> i32 {
        return self.level.clone();
    }
    

    pub fn setResourceLoadingLevel(&mut self, mut resourceLoadingLevel: Option<Rc<RefCell<ResourceLoadingLevel>>>) {
        self.resourceLoadingLevel = resourceLoadingLevel.clone();
        self.level = { let java_value = (jcall!(self.resourceLoadingLevel).getLevel()).clone(); java_value };
    }
    

    pub fn getResourceLoadingLevel(&mut self) -> Option<Rc<RefCell<ResourceLoadingLevel>>> {
        return self.resourceLoadingLevel.clone();
    }
}
impl std::ops::Deref for GameInitializedEvent {
    type Target = AllBinaryEventObject;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameInitializedEvent {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn for GameInitializedEvent {
    fn as_AllBinaryEventObject(&self) -> &crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &self.base }
    fn as_AllBinaryEventObject_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &mut self.base }
}


