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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::math::PositionStrings::PositionStrings;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::PCGameKey::PCGameKey;
use super::Input::Input;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PCKeyFactory {
    pub UNKNOWN: Option<Rc<RefCell<PCGameKey>>>,
    pub ENTER: Option<Rc<RefCell<PCGameKey>>>,
    pub _A: Option<Rc<RefCell<PCGameKey>>>,
    pub _B: Option<Rc<RefCell<PCGameKey>>>,
    pub _C: Option<Rc<RefCell<PCGameKey>>>,
    pub _D: Option<Rc<RefCell<PCGameKey>>>,
    pub _E: Option<Rc<RefCell<PCGameKey>>>,
    pub _F: Option<Rc<RefCell<PCGameKey>>>,
    pub _G: Option<Rc<RefCell<PCGameKey>>>,
    pub _H: Option<Rc<RefCell<PCGameKey>>>,
    pub _I: Option<Rc<RefCell<PCGameKey>>>,
    pub _J: Option<Rc<RefCell<PCGameKey>>>,
    pub _K: Option<Rc<RefCell<PCGameKey>>>,
    pub _L: Option<Rc<RefCell<PCGameKey>>>,
    pub _M: Option<Rc<RefCell<PCGameKey>>>,
    pub _N: Option<Rc<RefCell<PCGameKey>>>,
    pub _O: Option<Rc<RefCell<PCGameKey>>>,
    pub _P: Option<Rc<RefCell<PCGameKey>>>,
    pub _Q: Option<Rc<RefCell<PCGameKey>>>,
    pub _R: Option<Rc<RefCell<PCGameKey>>>,
    pub _S: Option<Rc<RefCell<PCGameKey>>>,
    pub _T: Option<Rc<RefCell<PCGameKey>>>,
    pub _U: Option<Rc<RefCell<PCGameKey>>>,
    pub _V: Option<Rc<RefCell<PCGameKey>>>,
    pub _W: Option<Rc<RefCell<PCGameKey>>>,
    pub _X: Option<Rc<RefCell<PCGameKey>>>,
    pub _Y: Option<Rc<RefCell<PCGameKey>>>,
    pub _Z: Option<Rc<RefCell<PCGameKey>>>,
    pub a: Option<Rc<RefCell<PCGameKey>>>,
    pub b: Option<Rc<RefCell<PCGameKey>>>,
    pub c: Option<Rc<RefCell<PCGameKey>>>,
    pub d: Option<Rc<RefCell<PCGameKey>>>,
    pub e: Option<Rc<RefCell<PCGameKey>>>,
    pub f: Option<Rc<RefCell<PCGameKey>>>,
    pub g: Option<Rc<RefCell<PCGameKey>>>,
    pub h: Option<Rc<RefCell<PCGameKey>>>,
    pub i: Option<Rc<RefCell<PCGameKey>>>,
    pub j: Option<Rc<RefCell<PCGameKey>>>,
    pub k: Option<Rc<RefCell<PCGameKey>>>,
    pub l: Option<Rc<RefCell<PCGameKey>>>,
    pub m: Option<Rc<RefCell<PCGameKey>>>,
    pub n: Option<Rc<RefCell<PCGameKey>>>,
    pub o: Option<Rc<RefCell<PCGameKey>>>,
    pub p: Option<Rc<RefCell<PCGameKey>>>,
    pub q: Option<Rc<RefCell<PCGameKey>>>,
    pub r: Option<Rc<RefCell<PCGameKey>>>,
    pub s: Option<Rc<RefCell<PCGameKey>>>,
    pub t: Option<Rc<RefCell<PCGameKey>>>,
    pub u: Option<Rc<RefCell<PCGameKey>>>,
    pub v: Option<Rc<RefCell<PCGameKey>>>,
    pub w: Option<Rc<RefCell<PCGameKey>>>,
    pub x: Option<Rc<RefCell<PCGameKey>>>,
    pub y: Option<Rc<RefCell<PCGameKey>>>,
    pub z: Option<Rc<RefCell<PCGameKey>>>,
    pub ZERO: Option<Rc<RefCell<PCGameKey>>>,
    pub ONE: Option<Rc<RefCell<PCGameKey>>>,
    pub TWO: Option<Rc<RefCell<PCGameKey>>>,
    pub THREE: Option<Rc<RefCell<PCGameKey>>>,
    pub FOUR: Option<Rc<RefCell<PCGameKey>>>,
    pub FIVE: Option<Rc<RefCell<PCGameKey>>>,
    pub SIX: Option<Rc<RefCell<PCGameKey>>>,
    pub SEVEN: Option<Rc<RefCell<PCGameKey>>>,
    pub EIGHT: Option<Rc<RefCell<PCGameKey>>>,
    pub NINE: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_UP: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_DOWN: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_LEFT: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_RIGHT: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_UP2: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_DOWN2: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_LEFT2: Option<Rc<RefCell<PCGameKey>>>,
    pub DPAD_RIGHT2: Option<Rc<RefCell<PCGameKey>>>,
    pub COMMA: Option<Rc<RefCell<PCGameKey>>>,
    pub SPACE: Option<Rc<RefCell<PCGameKey>>>,
    pub DEL: Option<Rc<RefCell<PCGameKey>>>,
    pub STAR: Option<Rc<RefCell<PCGameKey>>>,
    pub QUESTION: Option<Rc<RefCell<PCGameKey>>>,
    pub PERIOD: Option<Rc<RefCell<PCGameKey>>>,
    pub ESCAPE: Option<Rc<RefCell<PCGameKey>>>,
    pub BACK_SPACE: Option<Rc<RefCell<PCGameKey>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PCKeyFactory
impl crate::java::lang::JavaCycles::JavaTrace for PCKeyFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UNKNOWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ENTER, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._A, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._B, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._C, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._D, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._E, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._F, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._G, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._H, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._I, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._J, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._K, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._L, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._M, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._N, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._O, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._P, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._Q, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._R, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._S, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._T, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._U, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._V, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._W, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._X, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._Y, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self._Z, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.a, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.b, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.c, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.d, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.e, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.f, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.g, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.h, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.i, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.j, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.k, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.l, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.m, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.n, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.o, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.p, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.q, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.r, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.s, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.t, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.u, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.v, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.w, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.x, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.y, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.z, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ZERO, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.TWO, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.THREE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.FOUR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.FIVE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SIX, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SEVEN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.EIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NINE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_UP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_DOWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_RIGHT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_UP2, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_DOWN2, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_LEFT2, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DPAD_RIGHT2, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.COMMA, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SPACE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DEL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.STAR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.QUESTION, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PERIOD, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ESCAPE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BACK_SPACE, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UNKNOWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ENTER);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._A);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._B);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._C);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._D);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._E);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._F);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._G);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._H);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._I);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._J);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._K);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._L);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._M);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._N);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._O);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._P);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._Q);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._R);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._S);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._T);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._U);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._V);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._W);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._X);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._Y);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self._Z);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.a);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.b);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.c);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.d);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.e);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.f);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.g);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.h);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.i);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.j);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.k);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.l);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.m);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.n);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.o);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.p);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.q);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.r);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.s);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.t);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.u);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.v);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.w);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.x);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.y);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.z);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ZERO);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.TWO);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.THREE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.FOUR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.FIVE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SIX);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SEVEN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.EIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NINE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_UP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_DOWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_RIGHT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_UP2);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_DOWN2);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_LEFT2);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DPAD_RIGHT2);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.COMMA);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SPACE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DEL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.STAR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.QUESTION);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PERIOD);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ESCAPE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BACK_SPACE);
    }
}

pub static PCKeyFactory_SINGLETON: crate::JavaStatic<Option<Rc<RefCell<PCKeyFactory>>>> = crate::JavaStatic::new(|| PCKeyFactory::new());

impl PCKeyFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            UNKNOWN: None,
            ENTER: None,
            _A: None,
            _B: None,
            _C: None,
            _D: None,
            _E: None,
            _F: None,
            _G: None,
            _H: None,
            _I: None,
            _J: None,
            _K: None,
            _L: None,
            _M: None,
            _N: None,
            _O: None,
            _P: None,
            _Q: None,
            _R: None,
            _S: None,
            _T: None,
            _U: None,
            _V: None,
            _W: None,
            _X: None,
            _Y: None,
            _Z: None,
            a: None,
            b: None,
            c: None,
            d: None,
            e: None,
            f: None,
            g: None,
            h: None,
            i: None,
            j: None,
            k: None,
            l: None,
            m: None,
            n: None,
            o: None,
            p: None,
            q: None,
            r: None,
            s: None,
            t: None,
            u: None,
            v: None,
            w: None,
            x: None,
            y: None,
            z: None,
            ZERO: None,
            ONE: None,
            TWO: None,
            THREE: None,
            FOUR: None,
            FIVE: None,
            SIX: None,
            SEVEN: None,
            EIGHT: None,
            NINE: None,
            DPAD_UP: None,
            DPAD_DOWN: None,
            DPAD_LEFT: None,
            DPAD_RIGHT: None,
            DPAD_UP2: None,
            DPAD_DOWN2: None,
            DPAD_LEFT2: None,
            DPAD_RIGHT2: None,
            COMMA: None,
            SPACE: None,
            DEL: None,
            STAR: None,
            QUESTION: None,
            PERIOD: None,
            ESCAPE: None,
            BACK_SPACE: None,
        };
        this.UNKNOWN = PCGameKey::new(254, String::from("UNKNOWN"));
        this.ENTER = PCGameKey::new(13, String::from("Enter"));
        this._A = PCGameKey::new(65, String::from("A"));
        this._B = PCGameKey::new(66, String::from("B"));
        this._C = PCGameKey::new(67, String::from("C"));
        this._D = PCGameKey::new(68, String::from("D"));
        this._E = PCGameKey::new(69, String::from("E"));
        this._F = PCGameKey::new(70, String::from("F"));
        this._G = PCGameKey::new(71, String::from("G"));
        this._H = PCGameKey::new(72, String::from("H"));
        this._I = PCGameKey::new(73, String::from("I"));
        this._J = PCGameKey::new(74, String::from("J"));
        this._K = PCGameKey::new(75, String::from("K"));
        this._L = PCGameKey::new(76, String::from("L"));
        this._M = PCGameKey::new(77, String::from("M"));
        this._N = PCGameKey::new(78, String::from("N"));
        this._O = PCGameKey::new(79, String::from("O"));
        this._P = PCGameKey::new(80, String::from("P"));
        this._Q = PCGameKey::new(81, String::from("Q"));
        this._R = PCGameKey::new(82, String::from("R"));
        this._S = PCGameKey::new(83, String::from("S"));
        this._T = PCGameKey::new(84, String::from("T"));
        this._U = PCGameKey::new(85, String::from("U"));
        this._V = PCGameKey::new(86, String::from("V"));
        this._W = PCGameKey::new(87, String::from("W"));
        this._X = PCGameKey::new(88, String::from("X"));
        this._Y = PCGameKey::new(89, String::from("Y"));
        this._Z = PCGameKey::new(90, String::from("Z"));
        this.a = PCGameKey::new(97, String::from("a"));
        this.b = PCGameKey::new(98, String::from("b"));
        this.c = PCGameKey::new(99, String::from("c"));
        this.d = PCGameKey::new(100, String::from("d"));
        this.e = PCGameKey::new(101, String::from("e"));
        this.f = PCGameKey::new(102, String::from("f"));
        this.g = PCGameKey::new(103, String::from("g"));
        this.h = PCGameKey::new(104, String::from("h"));
        this.i = PCGameKey::new(105, String::from("i"));
        this.j = PCGameKey::new(106, String::from("j"));
        this.k = PCGameKey::new(107, String::from("k"));
        this.l = PCGameKey::new(108, String::from("l"));
        this.m = PCGameKey::new(109, String::from("m"));
        this.n = PCGameKey::new(110, String::from("n"));
        this.o = PCGameKey::new(111, String::from("o"));
        this.p = PCGameKey::new(112, String::from("p"));
        this.q = PCGameKey::new(113, String::from("q"));
        this.r = PCGameKey::new(114, String::from("r"));
        this.s = PCGameKey::new(115, String::from("s"));
        this.t = PCGameKey::new(116, String::from("t"));
        this.u = PCGameKey::new(117, String::from("u"));
        this.v = PCGameKey::new(118, String::from("v"));
        this.w = PCGameKey::new(119, String::from("w"));
        this.x = PCGameKey::new(120, { let java_argument = ({ let java_field = jcall!(PositionStrings::getInstance()).X.clone(); java_field }).clone(); java_argument });
        this.y = PCGameKey::new(121, { let java_argument = ({ let java_field = jcall!(PositionStrings::getInstance()).Y.clone(); java_field }).clone(); java_argument });
        this.z = PCGameKey::new(122, String::from("z"));
        this.ZERO = PCGameKey::new(48, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ZERO.clone(); java_field }).clone(); java_argument });
        this.ONE = PCGameKey::new(49, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).ONE.clone(); java_field }).clone(); java_argument });
        this.TWO = PCGameKey::new(50, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).TWO.clone(); java_field }).clone(); java_argument });
        this.THREE = PCGameKey::new(51, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).THREE.clone(); java_field }).clone(); java_argument });
        this.FOUR = PCGameKey::new(52, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).FOUR.clone(); java_field }).clone(); java_argument });
        this.FIVE = PCGameKey::new(53, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).FIVE.clone(); java_field }).clone(); java_argument });
        this.SIX = PCGameKey::new(54, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).SIX.clone(); java_field }).clone(); java_argument });
        this.SEVEN = PCGameKey::new(55, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).SEVEN.clone(); java_field }).clone(); java_argument });
        this.EIGHT = PCGameKey::new(56, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).EIGHT.clone(); java_field }).clone(); java_argument });
        this.NINE = PCGameKey::new(57, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).NINE.clone(); java_field }).clone(); java_argument });
        this.DPAD_UP = PCGameKey::new(38, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).UP.clone(); java_field }).clone(); java_argument });
        this.DPAD_DOWN = PCGameKey::new(40, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).DOWN.clone(); java_field }).clone(); java_argument });
        this.DPAD_LEFT = PCGameKey::new(37, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).LEFT.clone(); java_field }).clone(); java_argument });
        this.DPAD_RIGHT = PCGameKey::new(39, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).RIGHT.clone(); java_field }).clone(); java_argument });
        this.DPAD_UP2 = this.DPAD_UP.clone();
        this.DPAD_DOWN2 = this.DPAD_DOWN.clone();
        this.DPAD_LEFT2 = this.DPAD_LEFT.clone();
        this.DPAD_RIGHT2 = this.DPAD_RIGHT.clone();
        this.COMMA = PCGameKey::new(44, String::from("COMMA"));
        this.SPACE = PCGameKey::new(32, String::from("SPACE"));
        this.DEL = PCGameKey::new(46, String::from("DEL"));
        this.STAR = PCGameKey::new(42, { let java_argument = ({ let java_field = jcall!(CommonPhoneStrings::getInstance()).STAR.clone(); java_field }).clone(); java_argument });
        this.QUESTION = PCGameKey::new(47, String::from("?"));
        this.PERIOD = PCGameKey::new(46, { let java_argument = ({ let java_field = jcall!(CommonSeps::getInstance()).PERIOD.clone(); java_field }).clone(); java_argument });
        this.ESCAPE = PCGameKey::new(27, String::from("Esc"));
        this.BACK_SPACE = PCGameKey::new(8, String::from("Backspace"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<PCKeyFactory>>> {
        return PCKeyFactory_SINGLETON.with(Clone::clone).clone();
    }
    

    pub fn isSubmission(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.ENTER) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isDelete(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.DEL) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isBackSpace(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.BACK_SPACE) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isUp(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.DPAD_UP) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&input, &self.DPAD_UP2) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isDown(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.DPAD_DOWN) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&input, &self.DPAD_DOWN2) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isLeft(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.DPAD_LEFT) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&input, &self.DPAD_LEFT2) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isRight(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.DPAD_RIGHT) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&input, &self.DPAD_RIGHT2) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    pub fn isEnter(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &self.ENTER) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            UNKNOWN: None,
            ENTER: None,
            _A: None,
            _B: None,
            _C: None,
            _D: None,
            _E: None,
            _F: None,
            _G: None,
            _H: None,
            _I: None,
            _J: None,
            _K: None,
            _L: None,
            _M: None,
            _N: None,
            _O: None,
            _P: None,
            _Q: None,
            _R: None,
            _S: None,
            _T: None,
            _U: None,
            _V: None,
            _W: None,
            _X: None,
            _Y: None,
            _Z: None,
            a: None,
            b: None,
            c: None,
            d: None,
            e: None,
            f: None,
            g: None,
            h: None,
            i: None,
            j: None,
            k: None,
            l: None,
            m: None,
            n: None,
            o: None,
            p: None,
            q: None,
            r: None,
            s: None,
            t: None,
            u: None,
            v: None,
            w: None,
            x: None,
            y: None,
            z: None,
            ZERO: None,
            ONE: None,
            TWO: None,
            THREE: None,
            FOUR: None,
            FIVE: None,
            SIX: None,
            SEVEN: None,
            EIGHT: None,
            NINE: None,
            DPAD_UP: None,
            DPAD_DOWN: None,
            DPAD_LEFT: None,
            DPAD_RIGHT: None,
            DPAD_UP2: None,
            DPAD_DOWN2: None,
            DPAD_LEFT2: None,
            DPAD_RIGHT2: None,
            COMMA: None,
            SPACE: None,
            DEL: None,
            STAR: None,
            QUESTION: None,
            PERIOD: None,
            ESCAPE: None,
            BACK_SPACE: None,
        }
    }
}

