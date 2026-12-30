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
use crate::org::allbinary::game::state::GameState::GameState;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct IntermissionFactory {
    pub START_LEVEL_INTERMISSION_GAME_STATE: Option<Rc<RefCell<GameState>>>,
    pub WAIT_LEVEL_INTERMISSION_GAME_STATE: Option<Rc<RefCell<GameState>>>,
    pub SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE: Option<Rc<RefCell<GameState>>>,
    pub SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE: Option<Rc<RefCell<GameState>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of IntermissionFactory
impl crate::java::lang::JavaCycles::JavaTrace for IntermissionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.START_LEVEL_INTERMISSION_GAME_STATE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.WAIT_LEVEL_INTERMISSION_GAME_STATE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.START_LEVEL_INTERMISSION_GAME_STATE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.WAIT_LEVEL_INTERMISSION_GAME_STATE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE);
    }
}

pub static IntermissionFactory_instance: crate::JavaStatic<Option<Rc<RefCell<IntermissionFactory>>>> = crate::JavaStatic::new(|| IntermissionFactory::new());

impl IntermissionFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            START_LEVEL_INTERMISSION_GAME_STATE: None,
            WAIT_LEVEL_INTERMISSION_GAME_STATE: None,
            SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE: None,
            SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE: None,
        };
        this.START_LEVEL_INTERMISSION_GAME_STATE = jcall!(GameStateFactory::getInstance()).createGameState(String::from("START_LEVEL_INTERMISSION_GAME_STATE"));
        this.WAIT_LEVEL_INTERMISSION_GAME_STATE = jcall!(GameStateFactory::getInstance()).createGameState(String::from("WAIT_LEVEL_INTERMISSION_GAME_STATE"));
        this.SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE = jcall!(GameStateFactory::getInstance()).createGameState(String::from("SHOW_RESULTS_LEVEL_INTERMISSION_GAME_STATE"));
        this.SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE = jcall!(GameStateFactory::getInstance()).createGameState(String::from("SHOW_HIGH_SCORE_LEVEL_INTERMISSION_GAME_STATE"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<IntermissionFactory>>> {
        return IntermissionFactory_instance.with(Clone::clone).clone();
    }
}

