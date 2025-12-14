(()=>{
    if(window._debug){
        console.log("[SY]code init!!")
    }
    window.autoShowAnswer = localStorage.getItem("autoShowAnswer") === "1";
    window.currentQid = localStorage.getItem("currentQid") || undefined;
    window.answers = {};
    window.createAnswerDiv = ()=>{
        if(!document.querySelector("#answer")){
            const answerSpan = document.createElement("div");
            answerSpan.id = "answer";
            answerSpan.style.position = "fixed"
            answerSpan.style.zIndex = "100000"
            answerSpan.style.right = "18px"
            answerSpan.style.color = "#bdbcbc"
            answerSpan.style.fontSize = "12px"
            answerSpan.style.bottom = "64px"
            document.body.append(answerSpan)
        }
    }
    window.setAnswers = (answers)=>{
        window.answers = answers
        if(autoShowAnswer && answers[window.currentQid]){
            window.createAnswerDiv();
            const ele = document.querySelector("#answer")
            if(ele){
                ele.innerHTML = answers[window.currentQid]
            }
        }
    }
    window.handleJsonParse = (text,o)=>{
        if(o && o.id && o.spid && o.program && o.subject){
            window.answers = {}
            console.log("[SY]01"+text)
        }
    }
    if(!window.orgJsonParse){
        window.orgJsonParse = JSON.parse;
        JSON.parse = function(text) {
            const o = window.orgJsonParse.apply(this, arguments);
            handleJsonParse(text,o)
            return o;
        };
    }

    window.onChangeCid = (questionId)=>{
        window.currentQid = questionId
        localStorage.setItem("currentQid",questionId)
        console.log("[SY]10"+questionId)
        const ele = document.querySelector("#answer")
        if(ele){
            ele.innerHTML = window.answers[window.currentQid] || ""
        }
    }
    window.handleJsonStringify = (o)=>{
        if(o && o.questionId && o.counter !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.questionId && o.questionNumber !== undefined && o.sectionName !== undefined){
            if(window.currentQid !== o.questionId){
                window.onChangeCid(o.questionId)
            }
        }else if(o && o.targetQuestionId && !o.targetQuestionNumber.startsWith("answer")&& !o.targetQuestionNumber.startsWith("section")){
            if(window.currentQid !== o.targetQuestionId){
                window.onChangeCid(o.targetQuestionId)
            }
        }
    }
    if(!window.orgJsonStringify){
        window.orgJsonStringify = JSON.stringify;
        JSON.stringify = function(o) {
            const r = window.orgJsonStringify.apply(this, arguments);
            window.handleJsonStringify(o)
            return r;
        };
    }

    window.hasQestionNumber = ()=>{
        const sn = document.querySelector(".question-number-display>div")
        return !!sn;
    }

    window.handleKey = ()=>{
        window.autoShowAnswer = !window.autoShowAnswer
        localStorage.setItem("autoShowAnswer",window.autoShowAnswer ? "1":"0");
        if(window.currentQid && (!window.answers[window.currentQid] || window.autoShowAnswer)){
            console.log("[SY]11"+window.currentQid)
        }
        if(!window.autoShowAnswer){
            document.querySelector("#answer") && document.querySelector("#answer").remove()
        }else{
            window.createAnswerDiv();
        }
    }
    if(!window.keydownBinded){
        window.keydownBinded = true;
        document.addEventListener('keydown', (event) => {
            if (event.ctrlKey) {
                window.handleKey()
            }
        });
    }

    if(!window.loopGetAnswer){
        window.loopGetAnswer = true;
        setInterval(()=>{
            if(!window.hasQestionNumber()){
                window.currentQid = undefined;
                const ele = document.querySelector("#answer")
                if(ele){
                    ele.innerHTML = ""
                }
            }else{
                console.log("[SY]02")
            }
        },500)
    }
})()


