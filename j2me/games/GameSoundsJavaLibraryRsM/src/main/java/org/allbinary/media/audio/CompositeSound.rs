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
use super::Sound::Sound;
use super::PlayerComposite::PlayerComposite;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CompositeSound {
    pub base: Sound,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CompositeSound
impl crate::java::lang::JavaCycles::JavaTrace for CompositeSound {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl CompositeSound {
    

    pub fn new_struct(mut resource: String) -> Self {
        let mut this = Self {
            base: Sound::new_struct(resource.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut resource: String) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(resource)))))
    }
    

    // throws Exception
    pub fn init(&mut self) {
        { let java_arguments = (PlayerComposite::new({ let java_argument = AllBinaryMediaManager::AllBinaryMediaManager::createPlayer({ let java_argument = { let java_arguments = (); <dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>::getResource(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }); java_argument }, 570).map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::media::Player::Player>>),); crate::org::allbinary::media::audio::Sound::SoundDyn::setPlayerP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::SoundInterface::SoundInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::SoundInterface::SoundInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CompositeSound Sound ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CompositeSound Sound ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Sound::default_struct(),
        }
    }
}
impl std::ops::Deref for CompositeSound {
    type Target = Sound;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CompositeSound {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CompositeSoundDyn: crate::org::allbinary::media::audio::Sound::SoundDyn {
    fn as_CompositeSound(&self) -> &CompositeSound;
    fn as_CompositeSound_mut(&mut self) -> &mut CompositeSound;
}
impl CompositeSoundDyn for CompositeSound {
    fn as_CompositeSound(&self) -> &CompositeSound { self }
    fn as_CompositeSound_mut(&mut self) -> &mut CompositeSound { self }
}

impl crate::org::allbinary::media::audio::Sound::SoundDyn for CompositeSound {
    fn as_Sound(&self) -> &crate::org::allbinary::media::audio::Sound::Sound { &self.base }
    fn as_Sound_mut(&mut self) -> &mut crate::org::allbinary::media::audio::Sound::Sound { &mut self.base }
}
impl crate::org::allbinary::media::audio::SoundInterface::SoundInterface for CompositeSound {
    fn getResource(&mut self) -> String { crate::org::allbinary::media::audio::Sound::Sound::getResource(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
    fn getPlayerP(&mut self) -> Option<Rc<RefCell<dyn crate::javax::microedition::media::Player::Player>>> { crate::org::allbinary::media::audio::Sound::Sound::getPlayerP(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
    fn init(&mut self) { Self::init(self) }
}
impl crate::Runnable for CompositeSound {
    fn run(&mut self) { crate::org::allbinary::media::audio::Sound::Sound::run(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
}


