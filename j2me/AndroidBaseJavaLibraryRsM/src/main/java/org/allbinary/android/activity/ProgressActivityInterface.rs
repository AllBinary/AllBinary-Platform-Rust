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
// package org.allbinary.android.activity
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Runnable;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait ProgressActivityInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn runOnUiThread(&mut self, action: Option<Rc<RefCell<dyn Runnable>>>);
    

    fn onDismissTitleProgressBar(&mut self);
    

    fn onShowTitleProgressBar(&mut self, value: i32, indeterminate: bool);
    

    fn onTitleProgressBarSetProgress(&mut self, value: i32);
}


