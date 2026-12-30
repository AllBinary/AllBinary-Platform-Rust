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
// package org.allbinary.game.score
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::io::ByteArrayInputStream::ByteArrayInputStream;
use crate::java::io::DataInputStream::DataInputStream;
// use crate::java::io::EOFException::EOFException;
use crate::java::io::IOException::IOException;
use crate::javax::microedition::rms::RecordComparator::RecordComparator;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScoreComparator {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub isHighestBest: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ScoreComparator
impl crate::java::lang::JavaCycles::JavaTrace for ScoreComparator {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
    }
}

impl RecordComparator for ScoreComparator {
    fn compare(&mut self, mut recordOne: Vec<i8>, mut recordTwo: Vec<i8>) -> i32 { Self::compare(self, recordOne, recordTwo) }
}

impl ScoreComparator {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut isHighestBest: bool) -> Self {
        let mut this = Self {
            logUtil: None,
            isHighestBest: false,
        };
        this.logUtil = LogUtil::getInstance();
        this.isHighestBest = isHighestBest.clone();
        this
    }

    pub fn new(mut isHighestBest: bool) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(isHighestBest)))))
    }
    

    pub fn getBestScore(&mut self) -> i64 {
        return (if self.isHighestBest { i64::MAX.clone() } else { 0 });
    }
    

    pub fn compare(&mut self, mut recordOne: Vec<i8>, mut recordTwo: Vec<i8>) -> i32 {
        let mut byteArrayInputStreamOne: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = crate::java::io::InputStream::InputStream::new1(recordOne.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
        let mut inputStreamOne: Option<Rc<RefCell<DataInputStream>>> = DataInputStream::new(byteArrayInputStreamOne.clone());
        let mut byteArrayInputStreamTwo: Option<Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>> = crate::java::io::InputStream::InputStream::new1(recordTwo.clone()).map(|reference| reference as Rc<RefCell<dyn crate::java::io::InputStream::InputStreamDyn>>);
        let mut inputStreamTwo: Option<Rc<RefCell<DataInputStream>>> = DataInputStream::new(byteArrayInputStreamTwo.clone());
        let mut scoreOne: i64 = 0_i64;
        let mut scoreTwo: i64 = 0_i64;
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(inputStreamOne).readUTF();
            jcall!(inputStreamTwo).readUTF();
            scoreOne = { let java_value = (jcall!(inputStreamOne).readLong()).clone(); java_value };
            scoreTwo = { let java_value = (jcall!(inputStreamTwo).readLong()).clone(); java_value };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("compare"), crate::java_into_object(e.clone()));
            }
        }
        if self.isHighestBest {
            return self.getHighTooLow(scoreOne.clone(), scoreTwo.clone());
        } else {
            return self.getLowTooHigh(scoreOne.clone(), scoreTwo.clone());
        }
    }
    

    pub fn getHighTooLow(&mut self, mut scoreOne: i64, mut scoreTwo: i64) -> i32 {
        if scoreOne > scoreTwo {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_PRECEDES.with(Clone::clone).clone();
        } else if scoreOne < scoreTwo {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_FOLLOWS.with(Clone::clone).clone();
        } else {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_EQUIVALENT.with(Clone::clone).clone();
        }
    }
    

    pub fn getLowTooHigh(&mut self, mut scoreOne: i64, mut scoreTwo: i64) -> i32 {
        if scoreOne < scoreTwo {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_PRECEDES.with(Clone::clone).clone();
        } else if scoreOne > scoreTwo {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_FOLLOWS.with(Clone::clone).clone();
        } else {
            return crate::javax::microedition::rms::RecordComparator::RecordComparator_EQUIVALENT.with(Clone::clone).clone();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RecordComparator>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RecordComparator>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ScoreComparator ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            isHighestBest: false,
        }
    }
}

