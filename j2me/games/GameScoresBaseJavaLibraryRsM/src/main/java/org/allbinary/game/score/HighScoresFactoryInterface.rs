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
use crate::org::allbinary::game::GameInfo::GameInfo;
use super::HighScoresResultsListener::HighScoresResultsListener;
use super::HighScoresHelperBaseInterface::HighScoresHelperBaseInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub trait HighScoresFactoryInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn fetchHighScores(&mut self, gameInfo: Option<Rc<RefCell<GameInfo>>>, highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>);
    

    fn fetchHighScoresPreload(&mut self, gameInfo: Option<Rc<RefCell<GameInfo>>>, highScoresResultsListener: Option<Rc<RefCell<dyn HighScoresResultsListener>>>, preload: bool);
    

    fn createHighScoresHelper(&mut self) -> Option<Rc<RefCell<dyn HighScoresHelperBaseInterface>>>;
}


