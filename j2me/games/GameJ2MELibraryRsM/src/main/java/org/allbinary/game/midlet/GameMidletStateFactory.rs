// Generated Code Do Not Modify
// package org.allbinary.game.midlet
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::state::GameState::GameState;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameMidletStateFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub currentGameState: Option<Rc<RefCell<GameState>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameMidletStateFactory
impl crate::java::lang::JavaCycles::JavaTrace for GameMidletStateFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.currentGameState, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.currentGameState);
    }
}

pub static GameMidletStateFactory_INSTANCE: crate::JavaStatic<Option<Rc<RefCell<GameMidletStateFactory>>>> = crate::JavaStatic::new(|| GameMidletStateFactory::new());

impl GameMidletStateFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            currentGameState: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.currentGameState = ({ let java_field = jcall!(GameStateFactory::getInstance()).NO_GAME_STATE.clone(); java_field }).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameMidletStateFactory>>> {
        return GameMidletStateFactory_INSTANCE.with(Clone::clone).clone();
    }
    

    pub fn getCurrentGameState(&mut self) -> Option<Rc<RefCell<GameState>>> {
        return self.currentGameState.clone();
    }
    

    pub fn setCurrentGameState(&mut self, mut currentGameState: Option<Rc<RefCell<GameState>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).CURRENT.clone(); java_field }).clone()).append(String::from(" GameState: ")).append(jcall!(StringUtil::getInstance()).toString(crate::java_into_object(currentGameState.clone()))).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setCurrentGameState"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.currentGameState = currentGameState.clone();
    }
}

