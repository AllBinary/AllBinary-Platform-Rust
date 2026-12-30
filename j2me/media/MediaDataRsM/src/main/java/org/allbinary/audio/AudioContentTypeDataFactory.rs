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
// package org.allbinary.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::AudioContentTypeData::AudioContentTypeData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AudioContentTypeDataFactory {
    pub MIME_AUDIO_TONE: Option<Rc<RefCell<AudioContentTypeData>>>,
    pub MIME_AUDIO_AMR: Option<Rc<RefCell<AudioContentTypeData>>>,
    pub MIME_AUDIO_AMR_WB: Option<Rc<RefCell<AudioContentTypeData>>>,
    pub MIME_AUDIO_WAV: Option<Rc<RefCell<AudioContentTypeData>>>,
    pub MIME_AUDIO_MIDI: Option<Rc<RefCell<AudioContentTypeData>>>,
    pub MIME_AUDIO_SP_MIDI: Option<Rc<RefCell<AudioContentTypeData>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AudioContentTypeDataFactory
impl crate::java::lang::JavaCycles::JavaTrace for AudioContentTypeDataFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_TONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_AMR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_AMR_WB, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_WAV, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_MIDI, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MIME_AUDIO_SP_MIDI, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_TONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_AMR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_AMR_WB);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_WAV);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_MIDI);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MIME_AUDIO_SP_MIDI);
    }
}

pub static AudioContentTypeDataFactory_instance: crate::JavaStatic<Option<Rc<RefCell<AudioContentTypeDataFactory>>>> = crate::JavaStatic::new(|| AudioContentTypeDataFactory::new());

impl AudioContentTypeDataFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AudioContentTypeDataFactory>>> {
        return AudioContentTypeDataFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            MIME_AUDIO_TONE: None,
            MIME_AUDIO_AMR: None,
            MIME_AUDIO_AMR_WB: None,
            MIME_AUDIO_WAV: None,
            MIME_AUDIO_MIDI: None,
            MIME_AUDIO_SP_MIDI: None,
        };
        this.MIME_AUDIO_TONE = AudioContentTypeData::new(String::from("audio/x-tone-seq"));
        this.MIME_AUDIO_AMR = AudioContentTypeData::new(String::from("audio/amr"));
        this.MIME_AUDIO_AMR_WB = AudioContentTypeData::new(String::from("audio/amr-wb"));
        this.MIME_AUDIO_WAV = AudioContentTypeData::new(String::from("audio/x-wav"));
        this.MIME_AUDIO_MIDI = AudioContentTypeData::new(String::from("audio/midi"));
        this.MIME_AUDIO_SP_MIDI = AudioContentTypeData::new(String::from("audio/sp-midi"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}

