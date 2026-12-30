// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
use crate::javax::microedition::media::Player::Player;
use crate::org::allbinary::string::CommonStrings::CommonStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PlayerStateUtil {
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub UNREALIZED: String,
    pub REALIZED: String,
    pub PREFETCHED: String,
    pub STARTED: String,
    pub CLOSED: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PlayerStateUtil
impl crate::java::lang::JavaCycles::JavaTrace for PlayerStateUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}

pub static PlayerStateUtil_instance: crate::JavaStatic<Option<Rc<RefCell<PlayerStateUtil>>>> = crate::JavaStatic::new(|| PlayerStateUtil::new());

impl PlayerStateUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            commonStrings: None,
            UNREALIZED: String::new(),
            REALIZED: String::new(),
            PREFETCHED: String::new(),
            STARTED: String::new(),
            CLOSED: String::new(),
        };
        this.commonStrings = CommonStrings::getInstance();
        this.UNREALIZED = String::from("UNREALIZED");
        this.REALIZED = String::from("REALIZED");
        this.PREFETCHED = String::from("PREFETCHED");
        this.STARTED = String::from("STARTED");
        this.CLOSED = String::from("CLOSED");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<PlayerStateUtil>>> {
        return PlayerStateUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn convert(&mut self, mut state: i32) -> String {
        if state == crate::javax::microedition::media::Player::Player_UNREALIZED.with(Clone::clone) {
            return self.UNREALIZED.clone();
        } else if state == crate::javax::microedition::media::Player::Player_REALIZED.with(Clone::clone) {
            return self.REALIZED.clone();
        } else if state == crate::javax::microedition::media::Player::Player_PREFETCHED.with(Clone::clone) {
            return self.PREFETCHED.clone();
        } else if state == crate::javax::microedition::media::Player::Player_STARTED.with(Clone::clone) {
            return self.STARTED.clone();
        } else if state == crate::javax::microedition::media::Player::Player_CLOSED.with(Clone::clone) {
            return self.CLOSED.clone();
        }
        return ({ let java_field = jcall!(self.commonStrings).UNKNOWN.clone(); java_field }).clone();
    }
}

