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
// package org.allbinary.game.init
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::GameInitializationInterfaceFactoryInterface::GameInitializationInterfaceFactoryInterface;
use super::GameInitializationInterface::GameInitializationInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicBuildGameInitializerFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicBuildGameInitializerFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicBuildGameInitializerFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static mut BasicBuildGameInitializerFactory_NULL_BASE_BUILD_GMAE_INITIALIZER_FACTORY: std::cell::LazyCell<Option<Rc<RefCell<dyn BasicBuildGameInitializerFactoryDyn>>>> = std::cell::LazyCell::new(|| BasicBuildGameInitializerFactory::new().map(|reference| reference as Rc<RefCell<dyn BasicBuildGameInitializerFactoryDyn>>));
impl GameInitializationInterfaceFactoryInterface for BasicBuildGameInitializerFactory {
    fn getInstance(&mut self) -> Option<Rc<RefCell<dyn GameInitializationInterface>>> { Self::getInstance(self) }
}

impl BasicBuildGameInitializerFactory {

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
    

    pub fn getInstance(&mut self) -> Option<Rc<RefCell<dyn GameInitializationInterface>>> {
        return crate::org::allbinary::game::init::BaseGameInitialization::BaseGameInitialization_NULL_BASE_GAME_INITIALIZATION.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::init::GameInitializationInterface::GameInitializationInterface>>);
    }
}
pub trait BasicBuildGameInitializerFactoryDyn: std::any::Any + crate::org::allbinary::game::init::GameInitializationInterfaceFactoryInterface::GameInitializationInterfaceFactoryInterface {
    fn as_BasicBuildGameInitializerFactory(&self) -> &BasicBuildGameInitializerFactory;
    fn as_BasicBuildGameInitializerFactory_mut(&mut self) -> &mut BasicBuildGameInitializerFactory;
}
impl BasicBuildGameInitializerFactoryDyn for BasicBuildGameInitializerFactory {
    fn as_BasicBuildGameInitializerFactory(&self) -> &BasicBuildGameInitializerFactory { self }
    fn as_BasicBuildGameInitializerFactory_mut(&mut self) -> &mut BasicBuildGameInitializerFactory { self }
}


