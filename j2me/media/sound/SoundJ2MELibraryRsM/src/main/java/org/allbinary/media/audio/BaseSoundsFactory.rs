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
// package org.allbinary.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::lang::Exception::*;
use super::SoundsFactoryInterface::SoundsFactoryInterface;
use super::Sound::Sound;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BaseSoundsFactory {
    pub initialized: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BaseSoundsFactory
impl crate::java::lang::JavaCycles::JavaTrace for BaseSoundsFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl SoundsFactoryInterface for BaseSoundsFactory {
    fn init(&mut self) { Self::init(self) }
    fn getSoundInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> { Self::getSoundInterfaceArray(self) }
    fn setInitialized(&mut self, mut initialized: bool) { Self::setInitialized(self, initialized) }
    fn isInitialized(&mut self) -> bool { Self::isInitialized(self) }
}

impl BaseSoundsFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            initialized: false,
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn init(&mut self) {
    }
    

    // throws Exception
    pub fn getSoundInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> {
        return vec![None; (0) as usize];
    }
    

    pub fn setInitialized(&mut self, mut initialized: bool) {
        self.initialized = initialized.clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return self.initialized.clone();
    }
}
pub trait BaseSoundsFactoryDyn: std::any::Any + crate::org::allbinary::media::audio::SoundsFactoryInterface::SoundsFactoryInterface {
    fn as_BaseSoundsFactory(&self) -> &BaseSoundsFactory;
    fn as_BaseSoundsFactory_mut(&mut self) -> &mut BaseSoundsFactory;
}
impl BaseSoundsFactoryDyn for BaseSoundsFactory {
    fn as_BaseSoundsFactory(&self) -> &BaseSoundsFactory { self }
    fn as_BaseSoundsFactory_mut(&mut self) -> &mut BaseSoundsFactory { self }
}


