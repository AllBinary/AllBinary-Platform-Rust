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
// package org.allbinary.ag.weapon.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::media::audio::CompositeSound::CompositeSound;
use crate::org::allbinary::media::audio::Sound::Sound;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ExplosionBasicSound {
    pub base: CompositeSound,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ExplosionBasicSound
impl crate::java::lang::JavaCycles::JavaTrace for ExplosionBasicSound {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut ExplosionBasicSound_soundInterface: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>> = std::cell::LazyCell::new(|| ExplosionBasicSound::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));

impl ExplosionBasicSound {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: CompositeSound::new_struct(String::from("resource:/wav/explosion.wav")),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>> {
        return unsafe { ExplosionBasicSound_soundInterface.clone() }.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::SoundInterface::SoundInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::SoundInterface::SoundInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ExplosionBasicSound CompositeSound Sound ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ExplosionBasicSound CompositeSound Sound ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ExplosionBasicSound CompositeSound Sound ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>));
        }
        this
    }
}
impl std::ops::Deref for ExplosionBasicSound {
    type Target = CompositeSound;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ExplosionBasicSound {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn for ExplosionBasicSound {
    fn as_CompositeSound(&self) -> &crate::org::allbinary::media::audio::CompositeSound::CompositeSound { &self.base }
    fn as_CompositeSound_mut(&mut self) -> &mut crate::org::allbinary::media::audio::CompositeSound::CompositeSound { &mut self.base }
}
impl crate::org::allbinary::media::audio::Sound::SoundDyn for ExplosionBasicSound {
    fn as_Sound(&self) -> &crate::org::allbinary::media::audio::Sound::Sound { &self.base.base }
    fn as_Sound_mut(&mut self) -> &mut crate::org::allbinary::media::audio::Sound::Sound { &mut self.base.base }
}
impl crate::org::allbinary::media::audio::SoundInterface::SoundInterface for ExplosionBasicSound {
    fn getResource(&mut self) -> String { crate::org::allbinary::media::audio::Sound::Sound::getResource(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
    fn getPlayerP(&mut self) -> Option<Rc<RefCell<dyn crate::javax::microedition::media::Player::Player>>> { crate::org::allbinary::media::audio::Sound::Sound::getPlayerP(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
    fn init(&mut self) { crate::org::allbinary::media::audio::CompositeSound::CompositeSound::init(crate::org::allbinary::media::audio::CompositeSound::CompositeSoundDyn::as_CompositeSound_mut(self)) }
}
impl crate::Runnable for ExplosionBasicSound {
    fn run(&mut self) { crate::org::allbinary::media::audio::Sound::Sound::run(crate::org::allbinary::media::audio::Sound::SoundDyn::as_Sound_mut(self)) }
}


