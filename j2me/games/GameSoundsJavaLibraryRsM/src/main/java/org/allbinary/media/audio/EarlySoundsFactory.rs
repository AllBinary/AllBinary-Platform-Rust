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
use super::BaseSoundsFactory::BaseSoundsFactory;
use super::Sound::Sound;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct EarlySoundsFactory {
    pub base: BaseSoundsFactory,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of EarlySoundsFactory
impl crate::java::lang::JavaCycles::JavaTrace for EarlySoundsFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static EarlySoundsFactory_instance: crate::JavaStatic<Option<Rc<RefCell<EarlySoundsFactory>>>> = crate::JavaStatic::new(|| EarlySoundsFactory::new());

impl EarlySoundsFactory {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BaseSoundsFactory::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn getSoundInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> {
        let mut soundInterfaceArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> = vec![None; (2) as usize];
        let mut index: i32 = 0;
        soundInterfaceArray[({ let value = index; index += 1; value }) as usize] = SelectSound::SelectSound::getInstance();
        soundInterfaceArray[({ let value = index; index += 1; value }) as usize] = ErrorSound::ErrorSound::getInstance();
        return soundInterfaceArray.clone();
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<EarlySoundsFactory>>> {
        return EarlySoundsFactory_instance.with(Clone::clone).clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::SoundsFactoryInterface::SoundsFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::SoundsFactoryInterface::SoundsFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " EarlySoundsFactory BaseSoundsFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " EarlySoundsFactory BaseSoundsFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn>>));
        }
        this
    }
}
impl std::ops::Deref for EarlySoundsFactory {
    type Target = BaseSoundsFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for EarlySoundsFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn for EarlySoundsFactory {
    fn as_BaseSoundsFactory(&self) -> &crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactory { &self.base }
    fn as_BaseSoundsFactory_mut(&mut self) -> &mut crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactory { &mut self.base }
}
impl crate::org::allbinary::media::audio::SoundsFactoryInterface::SoundsFactoryInterface for EarlySoundsFactory {
    fn init(&mut self) { crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactory::init(crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn::as_BaseSoundsFactory_mut(self)) }
    fn getSoundInterfaceArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> { Self::getSoundInterfaceArray(self) }
    fn setInitialized(&mut self, p1: bool) { crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactory::setInitialized(crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn::as_BaseSoundsFactory_mut(self), p1) }
    fn isInitialized(&mut self) -> bool { crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactory::isInitialized(crate::org::allbinary::media::audio::BaseSoundsFactory::BaseSoundsFactoryDyn::as_BaseSoundsFactory_mut(self)) }
}


