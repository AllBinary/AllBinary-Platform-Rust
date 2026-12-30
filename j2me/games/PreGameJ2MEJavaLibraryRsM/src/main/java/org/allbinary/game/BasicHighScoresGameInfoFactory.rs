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
// package org.allbinary.game
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::GameInfo::GameInfo;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicHighScoresGameInfoFactory {
    pub MULTI_PLAYER_SERVER: Option<Rc<RefCell<GameInfo>>>,
    pub SINGLE_PLAYER_SERVER: Option<Rc<RefCell<GameInfo>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicHighScoresGameInfoFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicHighScoresGameInfoFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MULTI_PLAYER_SERVER, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SINGLE_PLAYER_SERVER, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MULTI_PLAYER_SERVER);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SINGLE_PLAYER_SERVER);
    }
}

pub static BasicHighScoresGameInfoFactory_SINGLETON: crate::JavaStatic<Option<Rc<RefCell<BasicHighScoresGameInfoFactory>>>> = crate::JavaStatic::new(|| BasicHighScoresGameInfoFactory::new());

impl BasicHighScoresGameInfoFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            MULTI_PLAYER_SERVER: None,
            SINGLE_PLAYER_SERVER: None,
        };
        this.MULTI_PLAYER_SERVER = GameInfo::new(({ let java_field = jcall!(GameTypeFactory::GameTypeFactory::getInstance()).MULTI_PLAYER.clone(); java_field }).clone(), unsafe { crate::org::allbinary::game::GameMode::GameMode_SERVER.clone() }.clone(), ({ let java_field = jcall!(PlayerTypesFactory::PlayerTypesFactory::getInstance()).PLAYER_TYPE_ONE.clone(); java_field }).clone(), 0, 0);
        this.SINGLE_PLAYER_SERVER = GameInfo::new(({ let java_field = jcall!(GameTypeFactory::GameTypeFactory::getInstance()).SINGLE_PLAYER.clone(); java_field }).clone(), unsafe { crate::org::allbinary::game::GameMode::GameMode_SERVER.clone() }.clone(), ({ let java_field = jcall!(PlayerTypesFactory::PlayerTypesFactory::getInstance()).PLAYER_TYPE_ONE.clone(); java_field }).clone(), 0, 0);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicHighScoresGameInfoFactory>>> {
        return BasicHighScoresGameInfoFactory_SINGLETON.with(Clone::clone).clone();
    }
}

